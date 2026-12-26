//! The lowering of dynamic operation inputs from the model and its C
//! target.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::depth::Depth;
use metadata::registry::field::Fields;
use metadata::registry::variant::Variants;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::OperationNames;
use crate::header::layout::{Field, FieldType, PointerTarget, Scalar, Struct};
use crate::model::Model;
use crate::model::operation::Operation;
use crate::names::FieldName;
use crate::rust::dynamic::lowering::operations::Stem;
use crate::rust::dynamic::{self, Composite, Encoding, Form, InputKind, Member, Variant};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::{self, RenderError, member};
use crate::{cast, growth};
pub(crate) mod operations;

/// What the lowering reads and what it has lowered so far.
struct Lowering<'lowering, 'model> {
    /// The model.
    model: &'lowering Model<'model>,
    /// The fixed layouts.
    layouts: &'lowering mut Layouts,
    /// The places of the types that own a path.
    names: &'lowering TypeNames,
    /// The dynamic declarations, by C name.
    declarations: BTreeMap<&'lowering str, &'lowering Struct>,
    /// The prefix of the runtime's C types.
    type_prefix: &'lowering str,
    /// The module of each operation, by the base of its C names.
    bases: Vec<Stem>,
    /// The upstream operation of each module a type is placed in.
    placed: BTreeMap<Vec<String>, String>,
    /// The composite each C struct lowered to, or `None` for one this renderer does not render
    /// yet.
    lowered: BTreeMap<String, Option<usize>>,
    /// Whether the operation being lowered admits the inline Era carrier.
    extension: bool,
    /// The composites.
    composites: Vec<Composite>,
}

/// Where a composite is declared and what it mirrors.
struct Place {
    /// Where it is declared.
    path: ItemPath,
    /// The C struct it mirrors.
    c_name: String,
    /// What it holds, for its doc comment.
    source: String,
}

impl Lowering<'_, '_> {
    /// Lowers the input of `operation`, or returns `None` when a field has a form
    /// this renderer does not render yet.
    fn input(
        &mut self,
        operation: &Operation<'_>,
        names: &OperationNames,
        module: &[String],
        source: &str,
        kind: &InputKind,
    ) -> Result<Option<usize>, RenderError> {
        let input = names.input.as_ref().ok_or(RenderError::Malformed)?;
        let parameters = operation.input_parameters().map_err(RenderError::Model)?;
        let mut fields = Vec::new();
        for (index, parameter) in parameters.iter().enumerate() {
            if self.zero_sized(parameter.ty)? {
                continue;
            }
            let name = match parameter.name {
                Some(name) => naming::text(name),
                None => format!("{}", FieldName::Position(index)),
            };
            growth::push(&mut fields, (name, parameter.ty), rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
        let path = ItemPath { module: Vec::from(module), name: String::from(kind.type_name()) };
        let source = match kind {
            InputKind::Call(_) => format!("the arguments of the call `{source}`"),
            InputKind::Storage { prefix: _, hasher: _ } => {
                format!("the key of the storage entry `{source}`")
            }
            InputKind::Extension(_) | InputKind::RuntimeApi | InputKind::ViewFunction(_) => {
                format!("`{source}`")
            }
        };
        let place = Place { path, c_name: input.ty.clone(), source };
        self.composite(place, &input.fields, &fields)
    }

    /// Returns whether the type `id` encodes to no byte.
    fn zero_sized(&self, id: TypeId) -> Result<bool, RenderError> {
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        Ok(ty.fixed_size == Some(0))
    }

    /// Lowers the struct of C `fields` at `place`, whose upstream fields are `upstream`, by name
    /// and type, or returns `None` when a field has a form this renderer does not render yet.
    fn composite(
        &mut self,
        place: Place,
        fields: &[Field],
        upstream: &[(String, TypeId)],
    ) -> Result<Option<usize>, RenderError> {
        if let Some(lowered) = self.lowered.get(&place.c_name) {
            return Ok(*lowered);
        }
        let index = match self.members(fields, upstream)? {
            Some(members) => {
                let layout = [
                    self.c_layout(&members, dynamic::NARROW_POINTER)?,
                    self.c_layout(&members, dynamic::WIDE_POINTER)?,
                ];
                let Place { path, c_name, source } = place;
                let composite = Composite {
                    path,
                    c_name: c_name.clone(),
                    source,
                    members,
                    variants: None,
                    layout,
                };
                let index = self.composites.len();
                growth::push(&mut self.composites, composite, rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
                let _: Option<Option<usize>> = self.lowered.insert(c_name, Some(index));
                Some(index)
            }
            None => None,
        };
        Ok(index)
    }

    /// Lowers the C `fields` with their upstream fields, or returns `None` when one has a form
    /// this renderer does not render yet.
    fn members(
        &mut self,
        fields: &[Field],
        upstream: &[(String, TypeId)],
    ) -> Result<Option<Vec<Member>>, RenderError> {
        if fields.len() != upstream.len() {
            return Ok(None);
        }
        let mut members = Vec::new();
        let mut seen = BTreeSet::new();
        // reason: one upstream field per C field, checked above.
        for (field, (source, id)) in fields.iter().zip(upstream) {
            let Some(encoding) = self.field(field, *id)? else { return Ok(None) };
            let name = naming::field_name(source.as_bytes())?;
            if !seen.insert(name.clone()) {
                return Err(RenderError::ImportCollision);
            }
            let ty = member::spelled(self.model, *id, Depth::ROOT)?;
            let member = Member { name, source: source.clone(), ty, encoding };
            growth::push(&mut members, member, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        Ok(Some(members))
    }

    /// Lowers the C `field` of the upstream type `id`.
    fn field(&mut self, field: &Field, id: TypeId) -> Result<Option<Encoding>, RenderError> {
        if let Some(len) = field.array_len {
            return Ok(self.array(field, id, len)?.map(Encoding::Value));
        }
        match &field.ty {
            FieldType::Scalar(scalar) => Ok(self.scalar(*scalar, id)?.map(Encoding::Value)),
            FieldType::Named(c_name) => self.named(c_name, id),
            FieldType::Fields(_)
            | FieldType::Pointer { target: _, many: _ }
            | FieldType::Size
            | FieldType::Slice
            | FieldType::UnionFields(_) => Ok(None),
        }
    }

    /// Lowers the C array `field` of `len` elements of the upstream array type `id`.
    fn array(&self, field: &Field, id: TypeId, len: u32) -> Result<Option<Form>, RenderError> {
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        let (upstream, child) = match ty.source.type_def {
            TypeDef::Array { len: upstream, ty: child } => (upstream, child),
            TypeDef::Primitive(primitive) if field.ty == FieldType::Scalar(Scalar::U8) => {
                let wide = primitive
                    .encoded_len()
                    .is_some_and(|size| size == cast::widen_u32_to_usize(len));
                let element = Element::Scalar(Scalar::U8);
                return Ok(if wide { Some(Form::Array { element, len }) } else { None });
            }
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::Tuple(_)
            | TypeDef::BitSequence(_) => return Ok(None),
        };
        if upstream != len {
            return Ok(None);
        }
        let element = match &field.ty {
            FieldType::Scalar(scalar) => match self.scalar(*scalar, child)? {
                Some(Form::Fixed(element)) => element,
                Some(_) | None => return Ok(None),
            },
            FieldType::Named(c_name) => match self.layouts.index(c_name) {
                Some(index) if !self.layouts.get(index)?.checked => Element::Layout(index),
                Some(_) | None => return Ok(None),
            },
            FieldType::Fields(_)
            | FieldType::Pointer { target: _, many: _ }
            | FieldType::Size
            | FieldType::Slice
            | FieldType::UnionFields(_) => return Ok(None),
        };
        Ok(Some(Form::Array { element, len }))
    }

    /// Lowers a scalar of the upstream type `id`: the primitive itself, or its compact.
    fn scalar(&self, scalar: Scalar, id: TypeId) -> Result<Option<Form>, RenderError> {
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        Ok(match ty.source.type_def {
            TypeDef::Primitive(_) => Some(Form::Fixed(Element::Scalar(scalar))),
            TypeDef::Compact(_) if unsigned(scalar) => {
                Some(Form::Compact { element: Element::Scalar(scalar), access: String::new() })
            }
            TypeDef::Compact(_)
            | TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Tuple(_)
            | TypeDef::BitSequence(_) => None,
        })
    }

    /// Lowers the C struct `c_name` of the upstream type `id`: a fixed layout, or a dynamic
    /// declaration.
    fn named(&mut self, c_name: &str, id: TypeId) -> Result<Option<Encoding>, RenderError> {
        if let Some(index) = self.layouts.index(c_name) {
            if self.layouts.get(index)?.checked {
                return Ok(None);
            }
            return Ok(Some(Encoding::Value(Form::Fixed(Element::Layout(index)))));
        }
        let Some(declaration) = self.declarations.get(c_name).copied() else { return Ok(None) };
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        match ty.source.type_def {
            TypeDef::Variant(variants)
                if self.extension
                    && ty.path == [b"sp_runtime".as_slice(), b"generic", b"era", b"Era"] =>
            {
                Ok(if self.era(declaration, &variants)? {
                    Some(Encoding::Value(Form::Era))
                } else {
                    None
                })
            }
            TypeDef::Compact(_) => Ok(self.compact(declaration)?.map(Encoding::Value)),
            TypeDef::Primitive(Primitive::Str) if string_declaration(declaration) => {
                Ok(Some(Encoding::Value(Form::Utf8)))
            }
            TypeDef::Sequence(child) => Ok(self.sequence(declaration, child)?.map(Encoding::Value)),
            TypeDef::Composite(_) | TypeDef::Tuple(_) | TypeDef::Variant(_) => {
                let owned = self.names.for_id(self.model, id).cloned();
                let owned_path = owned.is_some();
                let path = match owned {
                    Some(path) => path,
                    None => match self.place(c_name) {
                        Some(path) => path,
                        None => return Ok(None),
                    },
                };
                let place = Place {
                    path,
                    c_name: String::from(c_name),
                    source: format!("`{}`", declaration.source),
                };
                let lowered = match ty.source.type_def {
                    TypeDef::Variant(variants) => {
                        if let Some(inner) = self.optional(&place, declaration, &variants)? {
                            return Ok(Some(Encoding::Optional(inner)));
                        }
                        self.enumeration(place, declaration, &ty.path, &variants)?
                    }
                    TypeDef::Composite(_)
                    | TypeDef::Tuple(_)
                    | TypeDef::Primitive(_)
                    | TypeDef::Array { len: _, ty: _ }
                    | TypeDef::Sequence(_)
                    | TypeDef::Compact(_)
                    | TypeDef::BitSequence(_) => {
                        let upstream = self.upstream(id)?;
                        if !owned_path
                            && let ([field], [(_, child)]) =
                                (declaration.fields.as_slice(), upstream.as_slice())
                        {
                            return self.field(field, *child);
                        }
                        self.composite(place, &declaration.fields, &upstream)?
                    }
                };
                Ok(lowered.map(|composite| Encoding::Value(Form::Composite(composite))))
            }
            TypeDef::Primitive(_) | TypeDef::Array { len: _, ty: _ } | TypeDef::BitSequence(_) => {
                Ok(None)
            }
        }
    }

    /// Returns whether the registry's Era and its C declaration carry one byte per mortal tag.
    fn era(&self, declaration: &Struct, variants: &Variants<'_>) -> Result<bool, RenderError> {
        let [kind, union] = declaration.fields.as_slice() else { return Ok(false) };
        let FieldType::UnionFields(alternatives) = &union.ty else { return Ok(false) };
        if !byte_field(kind)
            || variants.len() != u32::from(u8::MAX).saturating_add(1)
            || alternatives.len() != usize::from(u8::MAX)
        {
            return Ok(false);
        }
        for alternative in alternatives {
            let FieldType::Fields(fields) = &alternative.ty else { return Ok(false) };
            let [field] = fields.as_slice() else { return Ok(false) };
            if !byte_field(field) {
                return Ok(false);
            }
        }
        for variant in variants {
            let variant = variant.map_err(|_failure| RenderError::Malformed)?;
            if variant.index == 0 && variant.fields.is_empty() {
                continue;
            }
            if variant.index == 0 || variant.fields.len() != 1 {
                return Ok(false);
            }
            let field = variant
                .fields
                .iter()
                .next()
                .ok_or(RenderError::Malformed)?
                .map_err(|_failure| RenderError::Malformed)?;
            let ty = self.model.type_by_id(field.ty).ok_or(RenderError::Malformed)?;
            if ty.source.type_def != TypeDef::Primitive(Primitive::U8) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Lowers the enum declaration `declaration` of the upstream `variants` as the `Option` of
    /// its one field, when it has the variants `None` and `Some` of `Option`.
    fn optional(
        &mut self,
        place: &Place,
        declaration: &Struct,
        variants: &Variants<'_>,
    ) -> Result<Option<Form>, RenderError> {
        let mut upstream = Vec::new();
        for variant in variants {
            let variant = variant.map_err(|_failure| RenderError::Malformed)?;
            growth::push(&mut upstream, variant, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        let [none, some] = upstream.as_slice() else { return Ok(None) };
        let is_none = none.name == b"None" && none.index == 0 && none.fields.is_empty();
        let is_some = some.name == b"Some" && some.index == 1;
        if !(is_none && is_some) {
            return Ok(None);
        }
        let Some(child) = some.fields.iter().next() else { return Ok(None) };
        let child = child.map_err(|_failure| RenderError::Malformed)?;
        let [_, union] = declaration.fields.as_slice() else { return Ok(None) };
        let FieldType::UnionFields(alternatives) = &union.ty else { return Ok(None) };
        let [alternative] = alternatives.as_slice() else { return Ok(None) };
        let FieldType::Fields(payload) = &alternative.ty else { return Ok(None) };
        let [field] = payload.as_slice() else { return Ok(None) };
        if field.array_len.is_none()
            && let FieldType::Fields(fields) = &field.ty
        {
            return self.fixed_inline(place, fields, child.ty);
        }
        Ok(match self.field(field, child.ty)? {
            Some(Encoding::Value(inner)) => Some(inner),
            Some(Encoding::Optional(_)) | None => None,
        })
    }

    /// Lowers an inline fixed payload through the fixed layout owner.
    fn fixed_inline(
        &mut self,
        owner: &Place,
        fields: &[Field],
        id: TypeId,
    ) -> Result<Option<Form>, RenderError> {
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        let Some(bytes) = ty.fixed_size else { return Ok(None) };
        let c_name = format!("{}.value.some.value", owner.c_name);
        if let Some(index) = self.layouts.index(&c_name) {
            return self.inline_form(index);
        }
        let place = layout::Place {
            path: ItemPath {
                module: owner.path.module.clone(),
                name: format!("{}Fields", owner.path.name),
            },
            source: format!("the inline field of {}", owner.source),
            c_name,
        };
        let members = member::fields(self.model, id, Depth::ROOT)?;
        let checkpoint = self.layouts.len();
        let index = self.layouts.declare(place, fields, Some(bytes), &members)?;
        let form = self.inline_form(index)?;
        if form.is_none() {
            self.layouts.truncate(checkpoint);
        }
        Ok(form)
    }

    /// Returns the inline layout if the dynamic encoder supports its validation.
    fn inline_form(&self, index: usize) -> Result<Option<Form>, RenderError> {
        if self.layouts.get(index)?.checked {
            return Ok(None);
        }
        Ok(Some(Form::Fixed(Element::Layout(index))))
    }

    /// Lowers the enum declaration `declaration` at `place`, of the upstream `variants`, or
    /// returns `None` when a field has a form this renderer does not render yet.
    fn enumeration(
        &mut self,
        place: Place,
        declaration: &Struct,
        owner_path: &[&[u8]],
        variants: &Variants<'_>,
    ) -> Result<Option<usize>, RenderError> {
        if let Some(lowered) = self.lowered.get(&place.c_name) {
            return Ok(*lowered);
        }
        let alternatives = match declaration.fields.as_slice() {
            [kind] if kind.ty == FieldType::Scalar(Scalar::U8) => &[][..],
            [kind, union] if kind.ty == FieldType::Scalar(Scalar::U8) => match &union.ty {
                FieldType::UnionFields(alternatives) => alternatives.as_slice(),
                FieldType::Fields(_)
                | FieldType::Named(_)
                | FieldType::Pointer { target: _, many: _ }
                | FieldType::Scalar(_)
                | FieldType::Size
                | FieldType::Slice => return Ok(None),
            },
            _ => return Ok(None),
        };
        let mut lowered = Vec::new();
        for variant in variants {
            let variant = variant.map_err(|_failure| RenderError::Malformed)?;
            let source = naming::text(variant.name);
            let upstream = self.upstream_fields(&variant.fields)?;
            let alternative = alternatives
                .iter()
                .find(|alternative| alternative.source.as_deref() == Some(source.as_str()));
            let (members, alternative) = match alternative {
                Some(alternative) => {
                    let FieldType::Fields(payload) = &alternative.ty else { return Ok(None) };
                    let Some(members) = self.members(payload, &upstream)? else { return Ok(None) };
                    (members, Some(alternative.name.clone()))
                }
                None if upstream.is_empty() => (Vec::new(), None),
                None => return Ok(None),
            };
            let layout = [
                self.c_layout(&members, dynamic::NARROW_POINTER)?,
                self.c_layout(&members, dynamic::WIDE_POINTER)?,
            ];
            let name = naming::variant_name(
                self.model,
                &declaration.source,
                owner_path,
                &variant,
                variants,
            )?;
            let lowered_variant =
                Variant { name, source, index: variant.index, alternative, members, layout };
            growth::push(&mut lowered, lowered_variant, rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
        let layout = [enum_layout(&lowered, 0), enum_layout(&lowered, 1)];
        let layout = [
            layout[0].ok_or(RenderError::SizeOverflow)?,
            layout[1].ok_or(RenderError::SizeOverflow)?,
        ];
        let Place { path, c_name, source } = place;
        let composite = Composite {
            path,
            c_name: c_name.clone(),
            source,
            members: Vec::new(),
            variants: Some(lowered),
            layout,
        };
        let index = self.composites.len();
        growth::push(&mut self.composites, composite, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
        let _: Option<Option<usize>> = self.lowered.insert(c_name, Some(index));
        Ok(Some(index))
    }

    /// Lowers a compact declaration: the scalar or the layout of one integer it holds.
    fn compact(&self, declaration: &Struct) -> Result<Option<Form>, RenderError> {
        let [field] = declaration.fields.as_slice() else { return Ok(None) };
        if field.array_len.is_some() {
            return Ok(None);
        }
        Ok(match &field.ty {
            FieldType::Scalar(scalar) if unsigned(*scalar) => {
                Some(Form::Compact { element: Element::Scalar(*scalar), access: String::new() })
            }
            FieldType::Named(c_name) => {
                let Some(index) = self.layouts.index(c_name) else { return Ok(None) };
                self.integer(index, Depth::ROOT)?
                    .map(|access| Form::Compact { element: Element::Layout(index), access })
            }
            FieldType::Scalar(_)
            | FieldType::Fields(_)
            | FieldType::Pointer { target: _, many: _ }
            | FieldType::Size
            | FieldType::Slice
            | FieldType::UnionFields(_) => None,
        })
    }

    /// Returns the field accesses from the layout `index`, `depth` below a compact, to the one
    /// unsigned integer it holds.
    fn integer(&self, index: usize, depth: Depth) -> Result<Option<String>, RenderError> {
        let layout = self.layouts.get(index)?;
        let [field] = layout.fields.as_slice() else { return Ok(None) };
        if field.len.is_some() {
            return Ok(None);
        }
        Ok(match field.element {
            Element::Scalar(scalar) if unsigned(scalar) => Some(format!(".{}", field.name)),
            Element::Layout(inner) => {
                let inner_depth = depth.descend().map_err(rust::too_deep)?;
                self.integer(inner, inner_depth)?.map(|rest| format!(".{}{rest}", field.name))
            }
            Element::Scalar(_) => None,
        })
    }

    /// Lowers a sequence declaration of the upstream item type `child`.
    fn sequence(
        &mut self,
        declaration: &Struct,
        child: TypeId,
    ) -> Result<Option<Form>, RenderError> {
        let [values, length] = declaration.fields.as_slice() else { return Ok(None) };
        if length.ty != FieldType::Size {
            return Ok(None);
        }
        let FieldType::Pointer { target, many: true } = &values.ty else { return Ok(None) };
        let item = match target {
            PointerTarget::Scalar(scalar) => self.scalar(*scalar, child)?,
            PointerTarget::Named(c_name) => match self.named(c_name, child)? {
                Some(Encoding::Value(item)) => Some(item),
                Some(Encoding::Optional(_)) | None => None,
            },
            PointerTarget::Void => None,
        };
        Ok(match item {
            Some(
                item @ (Form::Fixed(_)
                | Form::Compact { element: _, access: _ }
                | Form::Array { element: _, len: _ }),
            ) => Some(Form::Elements(Box::new(item))),
            Some(item @ (Form::Elements(_) | Form::Items(_) | Form::Composite(_))) => {
                Some(Form::Items(Box::new(item)))
            }
            Some(Form::Era | Form::Utf8) | None => None,
        })
    }

    /// Returns the upstream fields among `fields` that encode to a byte.
    fn upstream_fields(&self, fields: &Fields<'_>) -> Result<Vec<(String, TypeId)>, RenderError> {
        let count = fields.len();
        let mut output = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let field = field.map_err(|_failure| RenderError::Malformed)?;
            if self.zero_sized(field.ty)? {
                continue;
            }
            let name = FieldName::new(field.name, cast::widen_u32_to_usize(count), index);
            growth::push(&mut output, (format!("{name}"), field.ty), rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
        Ok(output)
    }

    /// Returns the upstream fields of the composite or tuple `id` that encode to a byte.
    fn upstream(&self, id: TypeId) -> Result<Vec<(String, TypeId)>, RenderError> {
        let ty = self.model.type_by_id(id).ok_or(RenderError::Malformed)?;
        let mut all = Vec::new();
        match ty.source.type_def {
            TypeDef::Composite(fields) => {
                let count = fields.len();
                for (index, field) in fields.iter().enumerate() {
                    let field = field.map_err(|_failure| RenderError::Malformed)?;
                    let name = FieldName::new(field.name, cast::widen_u32_to_usize(count), index);
                    growth::push(&mut all, (format!("{name}"), field.ty), rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                }
            }
            TypeDef::Tuple(items) => {
                for (index, item) in items.iter().enumerate() {
                    let item = item.map_err(|_failure| RenderError::Malformed)?;
                    let name = format!("{}", FieldName::Position(index));
                    growth::push(&mut all, (name, item), rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                }
            }
            TypeDef::Primitive(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => return Err(RenderError::Malformed),
        }
        let mut output = Vec::new();
        for (name, item) in all {
            if !self.zero_sized(item)? {
                growth::push(&mut output, (name, item), rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
            }
        }
        Ok(output)
    }

    /// Returns the place of the dynamic struct `c_name`: the module of the operation whose base its
    /// name extends, and the rest of its name.
    fn place(&mut self, c_name: &str) -> Option<ItemPath> {
        let name = c_name.strip_prefix(self.type_prefix)?;
        for base in &self.bases {
            let Some(rest) = name.strip_prefix(base.base.as_str()) else { continue };
            let starts_upper = rest.bytes().next().is_some_and(|byte| byte.is_ascii_uppercase());
            if starts_upper && rest != "Arguments" && rest != "Input" {
                let _: Option<String> =
                    self.placed.insert(base.module.clone(), base.source.clone());
                return Some(ItemPath { module: base.module.clone(), name: String::from(rest) });
            }
        }
        None
    }

    /// Returns the C size and alignment of a struct of `members` where a pointer is
    /// `pointer` bytes.
    fn c_layout(&self, members: &[Member], pointer: u32) -> Result<(u32, u32), RenderError> {
        let mut size: u32 = 0;
        let mut align: u32 = 1;
        for member in members {
            let (member_size, member_align) = self.encoding_layout(&member.encoding, pointer)?;
            size = size.checked_next_multiple_of(member_align).ok_or(RenderError::SizeOverflow)?;
            size = size.checked_add(member_size).ok_or(RenderError::SizeOverflow)?;
            align = align.max(member_align);
        }
        size = size.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
        Ok((size, align))
    }

    /// Returns the C size and alignment of the field that holds `encoding`.
    fn encoding_layout(
        &self,
        encoding: &Encoding,
        pointer: u32,
    ) -> Result<(u32, u32), RenderError> {
        match encoding {
            Encoding::Value(form) => self.form_layout(form, pointer),
            Encoding::Optional(form) => {
                let (size, align) = self.form_layout(form, pointer)?;
                let offset = 1_u32.checked_next_multiple_of(align);
                let total = offset.and_then(|offset| offset.checked_add(size));
                let total = total.and_then(|total| total.checked_next_multiple_of(align));
                Ok((total.ok_or(RenderError::SizeOverflow)?, align))
            }
        }
    }

    /// Returns the C size and alignment of the field that holds `form`.
    fn form_layout(&self, form: &Form, pointer: u32) -> Result<(u32, u32), RenderError> {
        match form {
            Form::Fixed(element) | Form::Compact { element, access: _ } => {
                self.layouts.element_layout(element)
            }
            Form::Array { element, len } => {
                let (size, align) = self.layouts.element_layout(element)?;
                Ok((size.checked_mul(*len).ok_or(RenderError::SizeOverflow)?, align))
            }
            Form::Utf8 | Form::Elements(_) | Form::Items(_) => {
                Ok((pointer.checked_mul(2).ok_or(RenderError::SizeOverflow)?, pointer))
            }
            Form::Era => Ok((2, 1)),
            Form::Composite(index) => {
                let composite = self.composites.get(*index).ok_or(RenderError::Malformed)?;
                let [narrow, wide] = composite.layout;
                Ok(if pointer == dynamic::WIDE_POINTER { wide } else { narrow })
            }
        }
    }
}

/// Returns whether the declaration carries a primitive string as one byte slice.
fn string_declaration(declaration: &Struct) -> bool {
    matches!(
        declaration.fields.as_slice(),
        [field] if field.ty == FieldType::Slice && field.array_len.is_none()
    )
}

/// Returns whether a C field is one byte and has no array extent.
fn byte_field(field: &Field) -> bool {
    field.ty == FieldType::Scalar(Scalar::U8) && field.array_len.is_none()
}

/// Returns whether `scalar` is an unsigned integer, which a compact can hold.
const fn unsigned(scalar: Scalar) -> bool {
    matches!(scalar, Scalar::U8 | Scalar::U16 | Scalar::U32 | Scalar::U64)
}

/// Returns the C size and alignment of the struct of an enum's kind and the union of its
/// variants' fields, at the pointer width `width` of [`Variant::layout`].
fn enum_layout(variants: &[Variant], width: usize) -> Option<(u32, u32)> {
    let mut union_size: u32 = 0;
    let mut union_align: u32 = 1;
    let mut carries = false;
    for variant in variants {
        if variant.alternative.is_none() {
            continue;
        }
        carries = true;
        let (size, align) = *variant.layout.get(width)?;
        union_size = union_size.max(size);
        union_align = union_align.max(align);
    }
    if !carries {
        return Some((1, 1));
    }
    let union_size = union_size.checked_next_multiple_of(union_align)?;
    let offset = 1_u32.checked_next_multiple_of(union_align)?;
    let size = offset.checked_add(union_size)?.checked_next_multiple_of(union_align)?;
    Some((size, union_align))
}
