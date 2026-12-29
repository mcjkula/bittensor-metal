//! Record, enum, `Option`, `Result`, slice, cursor, array, tuple, and bit-sequence lowering for
//! the C header.

use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::Variants;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId, TypeIds};

use crate::header::builtins::{self, OptionParts, ResultParts};
use crate::header::layout::{Alias, Field, FieldType, PointerTarget, Scalar, Struct, View};
use crate::header::lowering::{self, Carrier, CursorCodec, CursorPlan, Lowerer};
use crate::header::naming::Role;
use crate::header::{self, LowerError};
use crate::model::Type;
use crate::names::{self, FieldName};
use crate::{cast, growth};

/// Byte size of one deduplicated decoded sequence cursor (`BT_ALIGN(8) uint8_t storage[40];`).
pub(crate) const SEQ_CURSOR_BYTES: u32 = 40;

impl Lowerer<'_, '_> {
    /// Lowers scale-info type `id` in `role`, caching its [`Carrier`] and emitting any required C
    /// alias or struct declarations.
    pub(crate) fn ensure_type(&mut self, id: TypeId, role: Role) -> Result<Carrier, LowerError> {
        if builtins::is_raw_byte_sequence(self.model, id)?
            || builtins::is_string_type(self.model, id)?
        {
            return Ok(Carrier::Slice);
        }
        let (unwrapped, _) = builtins::unwrap_transparent(self.model, id)?;
        let canonical = self.model.canonical_id(unwrapped);
        let ty = self.model.type_by_id(canonical).ok_or(LowerError::Malformed)?;
        if ty.fixed_size == Some(0) {
            return Ok(Carrier::Unit);
        }
        if let Some(builtin) = builtins::match_builtin(self.model, canonical) {
            return Ok(Carrier::Builtin(builtin));
        }
        if let TypeDef::Primitive(primitive) = ty.source.type_def {
            return primitive_carrier(primitive);
        }
        let effective_role =
            if self.names.needs_distinct_view(self.model, canonical) { role } else { Role::Input };
        if let Some(cached) = self.carriers.get(&(canonical, effective_role)) {
            return Ok(cached.clone());
        }
        if self.in_progress.contains(&(canonical, effective_role)) {
            let name =
                self.names.full_c_name(self.model, self.runtime_name, canonical, effective_role)?;
            return Ok(Carrier::Struct(name));
        }
        let _: bool = self.in_progress.insert((canonical, effective_role));
        let lowered = self.lower_compound(canonical, ty, effective_role);
        let _: bool = self.in_progress.remove(&(canonical, effective_role));
        let carrier = lowered?;
        let _: Option<Carrier> = self.carriers.insert((canonical, effective_role), carrier.clone());
        Ok(carrier)
    }

    /// Lowers a field's type `id` in `role`, turning cycle-breaking targets in `Role::Input` into
    /// `const T *` pointers so no C by-value struct cycle can form.
    pub(crate) fn ensure_field_carrier(
        &mut self,
        id: TypeId,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let carrier = self.ensure_type(id, role)?;
        if role != Role::Input {
            return Ok(carrier);
        }
        if builtins::is_raw_byte_sequence(self.model, id)?
            || builtins::is_string_type(self.model, id)?
        {
            return Ok(carrier);
        }
        let (unwrapped, _) = builtins::unwrap_transparent(self.model, id)?;
        let canonical = self.model.canonical_id(unwrapped);
        if self.pointer_targets.contains(&canonical)
            && let Carrier::Struct(name) = carrier
        {
            return Ok(Carrier::Pointer(name));
        }
        Ok(carrier)
    }

    /// Lowers `id` for a standalone position (operation output, single storage key, cursor item,
    /// or slice element), wrapping inline C arrays into named structs (`Bt<Stem>Bytes<N>` or
    /// `Bt<Stem><Elem>Array<N>`).
    pub(crate) fn ensure_standalone_carrier(
        &mut self,
        id: TypeId,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let carrier = self.ensure_type(id, role)?;
        match carrier {
            Carrier::Array { elem, len } => self.wrap_array_struct(id, role, &elem, len),
            Carrier::Pointer(name) => Ok(Carrier::Struct(name)),
            Carrier::Unit
            | Carrier::Scalar(_)
            | Carrier::Slice
            | Carrier::Builtin(_)
            | Carrier::Wide(_)
            | Carrier::UnitEnum(_)
            | Carrier::Struct(_) => Ok(carrier),
        }
    }

    /// Lowers `id` into an optional standalone C type name (`None` for zero-sized `Unit`).
    pub(crate) fn ensure_standalone_c_name(
        &mut self,
        id: TypeId,
        role: Role,
    ) -> Result<Option<String>, LowerError> {
        let carrier = self.ensure_standalone_carrier(id, role)?;
        match carrier {
            Carrier::Unit => Ok(None),
            Carrier::Scalar(_)
            | Carrier::Slice
            | Carrier::Builtin(_)
            | Carrier::Wide(_)
            | Carrier::Array { elem: _, len: _ }
            | Carrier::UnitEnum(_)
            | Carrier::Struct(_)
            | Carrier::Pointer(_) => {
                Ok(Some(String::from(carrier.c_type_name().ok_or(LowerError::Malformed)?)))
            }
        }
    }

    /// Lowers all data-carrying fields of a scale-info `Fields` list.
    pub(crate) fn lower_field_list(
        &mut self,
        fields: &Fields<'_>,
        role: Role,
    ) -> Result<Vec<Field>, LowerError> {
        let carried = collect_carried_fields(self.model, fields)?;
        let count = carried.len();
        let mut output =
            growth::with_room(count, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        for (position, entry) in carried.into_iter().enumerate() {
            let carrier = self.ensure_field_carrier(entry.ty, role)?;
            let (ty, array_len) = carrier.to_field_type()?;
            let c_name = match entry.name {
                Some(bytes) => names::c_field_identifier(bytes).map_err(LowerError::Name)?,
                None => format!("{}", FieldName::new(None, count, position)),
            };
            let source = entry.name.map(lowering::ascii_text);
            growth::push(
                &mut output,
                Field { name: c_name, ty, array_len, source },
                header::MAX_FIELDS,
            )
            .map_err(LowerError::Growth)?;
        }
        Ok(output)
    }

    /// Wraps an inline fixed array into a named struct (`Bt<Stem>Bytes<N>` or
    /// `Bt<Stem><Elem>Array<N>`).
    fn wrap_array_struct(
        &mut self,
        id: TypeId,
        role: Role,
        elem: &Carrier,
        len: u32,
    ) -> Result<Carrier, LowerError> {
        let (unwrapped, _) = builtins::unwrap_transparent(self.model, id)?;
        let canonical = self.model.canonical_id(unwrapped);
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let field_name =
            if matches!(elem, Carrier::Scalar(Scalar::U8)) { "bytes" } else { "items" };
        let (field_ty, _) = elem.to_field_type()?;
        let field = Field {
            name: String::from(field_name),
            ty: field_ty,
            array_len: Some(len),
            source: None,
        };
        let declaration = Struct {
            name: name.clone(),
            fields: vec![field],
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Lowers a non-primitive, non-builtin compound type `canonical` in `role`.
    fn lower_compound(
        &mut self,
        canonical: TypeId,
        ty: &Type<'_>,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        if ty.recursive && role == Role::View {
            return self.lower_recursive_view(canonical);
        }
        if let Some(opt) = builtins::match_option(self.model, canonical) {
            return self.lower_option(canonical, opt, role);
        }
        if builtins::is_fieldless_variant(self.model, canonical)? {
            return self.lower_unit_enum(canonical);
        }
        if let Some(result_parts) = builtins::match_result(self.model, canonical) {
            return self.lower_result(canonical, result_parts, role);
        }
        match ty.source.type_def {
            TypeDef::Sequence(elem) => self.lower_sequence(canonical, elem, role),
            TypeDef::Array { len: 0, ty: _ } => Ok(Carrier::Unit),
            TypeDef::Array { len, ty: elem } => self.lower_array(canonical, elem, len, role),
            TypeDef::Tuple(items) => self.lower_tuple(canonical, &items, role),
            TypeDef::BitSequence(_) => self.lower_bit_sequence(canonical, role),
            TypeDef::Composite(fields) => self.lower_composite(canonical, &fields, role),
            TypeDef::Variant(variants) => self.lower_variant(canonical, &variants, role),
            TypeDef::Primitive(primitive) => primitive_carrier(primitive),
            TypeDef::Compact(_) => Err(LowerError::Malformed),
        }
    }

    /// Emits `{ BtSlice encoded; }` for a recursive type decoded in `Role::View`.
    fn lower_recursive_view(&mut self, canonical: TypeId) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, Role::View)?;
        let field = Field {
            name: String::from("encoded"),
            ty: FieldType::Slice,
            array_len: None,
            source: None,
        };
        let declaration = Struct {
            name: name.clone(),
            fields: vec![field],
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: false,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Emits `typedef uint8_t Bt<Stem><Name>;` for a fieldless or empty variant enum.
    fn lower_unit_enum(&mut self, canonical: TypeId) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, Role::Input)?;
        let alias = Alias {
            name: name.clone(),
            target: String::from("uint8_t"),
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
        };
        lowering::insert_alias(self, alias)?;
        Ok(Carrier::UnitEnum(name))
    }

    /// Emits `Bt<Stem>Opt<Elem>` (`{ <Elem> value; BtBool present; }`, or `{ BtBool present; }`
    /// for `Option<()>`).
    fn lower_option(
        &mut self,
        canonical: TypeId,
        opt: OptionParts,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let mut fields = Vec::new();
        if self.model.type_carries_data(opt.some_ty).map_err(|_err| LowerError::Malformed)? {
            let inner = self.ensure_field_carrier(opt.some_ty, role)?;
            let (ty, array_len) = inner.to_field_type()?;
            fields.push(Field { name: String::from("value"), ty, array_len, source: None });
        }
        fields.push(Field {
            name: String::from("present"),
            ty: FieldType::Scalar(Scalar::Bool),
            array_len: None,
            source: None,
        });
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Emits `Bt<Stem>Result<Ok><Err>` with unwrapped 1-field union arms.
    fn lower_result(
        &mut self,
        canonical: TypeId,
        parts: ResultParts,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let mut arms = Vec::new();
        if self.model.type_carries_data(parts.ok_ty).map_err(|_err| LowerError::Malformed)? {
            let ok_carrier = self.ensure_field_carrier(parts.ok_ty, role)?;
            let (ty, array_len) = ok_carrier.to_field_type()?;
            arms.push(Field {
                name: String::from("ok"),
                ty,
                array_len,
                source: Some(String::from("Ok")),
            });
        }
        if self.model.type_carries_data(parts.err_ty).map_err(|_err| LowerError::Malformed)? {
            let err_carrier = self.ensure_field_carrier(parts.err_ty, role)?;
            let (ty, array_len) = err_carrier.to_field_type()?;
            arms.push(Field {
                name: String::from("err"),
                ty,
                array_len,
                source: Some(String::from("Err")),
            });
        }
        let fields = vec![
            Field {
                name: String::from("kind"),
                ty: FieldType::Scalar(Scalar::U8),
                array_len: None,
                source: None,
            },
            Field {
                name: String::from("value"),
                ty: FieldType::UnionFields(arms),
                array_len: None,
                source: None,
            },
        ];
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Lowers a non-byte sequence: `Bt<Stem><Elem>Slice` in `Role::Input`, deduplicated
    /// `Bt<Stem><Elem>Cursor` in `Role::View`.
    fn lower_sequence(
        &mut self,
        canonical: TypeId,
        elem: TypeId,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        match role {
            Role::Input => self.lower_input_slice(canonical, elem),
            Role::View => self.lower_view_cursor(canonical, elem),
        }
    }

    /// Emits `Bt<Stem><Elem>Slice { const <Elem> *ptr; size_t len; }` (or `{ size_t len; }` for
    /// zero-sized elements).
    fn lower_input_slice(
        &mut self,
        canonical: TypeId,
        elem: TypeId,
    ) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, Role::Input)?;
        let mut fields = Vec::new();
        if self.model.type_carries_data(elem).map_err(|_err| LowerError::Malformed)? {
            let item = self.ensure_standalone_carrier(elem, Role::Input)?;
            let target = carrier_pointer_target(&item)?;
            fields.push(Field {
                name: String::from("ptr"),
                ty: FieldType::Pointer { target, many: true },
                array_len: None,
                source: None,
            });
        }
        fields.push(Field {
            name: String::from("len"),
            ty: FieldType::Size,
            array_len: None,
            source: None,
        });
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: true,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Emits or reuses a deduplicated `Bt<Stem><Elem>Cursor` and registers `elem`'s codec tag.
    fn lower_view_cursor(
        &mut self,
        canonical: TypeId,
        elem: TypeId,
    ) -> Result<Carrier, LowerError> {
        let cursor_name =
            self.names.full_c_name(self.model, self.runtime_name, canonical, Role::View)?;
        let item_c_type = self.ensure_standalone_c_name(elem, Role::View)?;
        let cursor_tail =
            cursor_name.strip_prefix(&self.runtime_name.type_prefix).unwrap_or(&cursor_name);
        let base_pascal = String::from(cursor_tail.strip_suffix("Cursor").unwrap_or(cursor_tail));
        let base_snake = names::dedup_snake(
            &names::identifier(base_pascal.as_bytes(), names::Case::Snake)
                .map_err(LowerError::Name)?,
        );
        let next_function = format!("{}{base_snake}_cursor_next", self.runtime_name.fn_prefix);
        let plan_index = if let Some(&existing) = self.cursors_by_name.get(&cursor_name) {
            existing
        } else {
            let index = self.cursors.len();
            let _: Option<usize> = self.cursors_by_name.insert(cursor_name.clone(), index);
            self.cursors.push(CursorPlan {
                cursor_name: cursor_name.clone(),
                next_function: next_function.clone(),
                item_c_type: item_c_type.clone(),
                codecs: Vec::new(),
            });
            let view = View {
                base_pascal,
                base_snake,
                item_type: match &item_c_type {
                    Some(name) => name.clone(),
                    None => String::new(),
                },
                next_function,
                item_value_type: item_c_type,
            };
            let declaration = Struct {
                name: cursor_name.clone(),
                fields: vec![Field {
                    name: String::from("storage"),
                    ty: FieldType::AlignedStorage(SEQ_CURSOR_BYTES),
                    array_len: None,
                    source: None,
                }],
                source: type_source(self.model, canonical),
                type_id: Some(canonical),
                type_index: self.model.type_index(canonical),
                view: Some(view),
                is_input: false,
            };
            lowering::insert_struct(self, declaration)?;
            index
        };
        let key = (elem, cursor_name.clone());
        if !self.cursor_tags.contains_key(&key) {
            let tag = self.next_cursor_tag;
            self.next_cursor_tag =
                self.next_cursor_tag.checked_add(1).ok_or(LowerError::SizeOverflow)?;
            let _: Option<u32> = self.cursor_tags.insert(key, tag);
            let plan = self.cursors.get_mut(plan_index).ok_or(LowerError::Malformed)?;
            plan.codecs.push(CursorCodec { tag, elem_ty: elem });
        }
        Ok(Carrier::Struct(cursor_name))
    }

    /// Lowers a fixed-length array `[elem; len]`.
    fn lower_array(
        &mut self,
        canonical: TypeId,
        elem: TypeId,
        len: u32,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        if !self.model.type_carries_data(elem).map_err(|_err| LowerError::Malformed)? {
            return Ok(Carrier::Unit);
        }
        let elem_ty = self.model.type_by_id(elem).ok_or(LowerError::Malformed)?;
        if role == Role::View && elem_ty.fixed_size.is_none() {
            return self.lower_view_cursor(canonical, elem);
        }
        let elem_carrier = self.ensure_field_carrier(elem, role)?;
        let normalized_elem = match elem_carrier {
            Carrier::Array { elem: inner_elem, len: inner_len } => {
                self.wrap_array_struct(elem, role, &inner_elem, inner_len)?
            }
            Carrier::Unit
            | Carrier::Scalar(_)
            | Carrier::Slice
            | Carrier::Builtin(_)
            | Carrier::Wide(_)
            | Carrier::UnitEnum(_)
            | Carrier::Struct(_)
            | Carrier::Pointer(_) => elem_carrier,
        };
        Ok(Carrier::Array { elem: Box::new(normalized_elem), len })
    }

    /// Lowers a non-empty anonymous tuple into `Bt<Stem>Tuple<A><B>...`.
    fn lower_tuple(
        &mut self,
        canonical: TypeId,
        items: &TypeIds<'_>,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let mut carried = Vec::new();
        for item in items {
            let item_id = item.map_err(|_err| LowerError::Malformed)?;
            if self.model.type_carries_data(item_id).map_err(|_err| LowerError::Malformed)? {
                carried.push(item_id);
            }
        }
        if carried.is_empty() {
            return Ok(Carrier::Unit);
        }
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let count = carried.len();
        let mut fields =
            growth::with_room(count, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        for (position, item_id) in carried.into_iter().enumerate() {
            let carrier = self.ensure_field_carrier(item_id, role)?;
            let (ty, array_len) = carrier.to_field_type()?;
            let field_name = format!("{}", FieldName::new(None, count, position));
            growth::push(
                &mut fields,
                Field { name: field_name, ty, array_len, source: None },
                header::MAX_FIELDS,
            )
            .map_err(LowerError::Growth)?;
        }
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Lowers a bit sequence into `{ uint32_t bit_length; BtSlice storage; }`.
    fn lower_bit_sequence(&mut self, canonical: TypeId, role: Role) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let fields = vec![
            Field {
                name: String::from("bit_length"),
                ty: FieldType::Scalar(Scalar::U32),
                array_len: None,
                source: None,
            },
            Field {
                name: String::from("storage"),
                ty: FieldType::Slice,
                array_len: None,
                source: None,
            },
        ];
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Lowers a composite struct.
    fn lower_composite(
        &mut self,
        canonical: TypeId,
        fields: &Fields<'_>,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let lowered = self.lower_field_list(fields, role)?;
        if lowered.is_empty() {
            return Ok(Carrier::Unit);
        }
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let declaration = Struct {
            name: name.clone(),
            fields: lowered,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }

    /// Lowers a data-carrying variant enum, unwrapping 1-field arms directly into the union and
    /// reusing standalone call `Args` structs for multi-field pallet call variants.
    fn lower_variant(
        &mut self,
        canonical: TypeId,
        variants: &Variants<'_>,
        role: Role,
    ) -> Result<Carrier, LowerError> {
        let name = self.names.full_c_name(self.model, self.runtime_name, canonical, role)?;
        let mut arms = Vec::new();
        for variant in variants {
            let variant = variant.map_err(|_err| LowerError::Malformed)?;
            let carried = collect_carried_fields(self.model, &variant.fields)?;
            if carried.is_empty() {
                continue;
            }
            let arm_name = names::c_field_identifier(variant.name).map_err(LowerError::Name)?;
            let arm_source = Some(lowering::ascii_text(variant.name));
            let arm = if carried.len() == 1
                && let Some(sole) = carried.first()
            {
                let carrier = self.ensure_field_carrier(sole.ty, role)?;
                let (ty, array_len) = carrier.to_field_type()?;
                Field { name: arm_name, ty, array_len, source: arm_source }
            } else if role == Role::Input
                && let Some(args_name) =
                    self.call_variant_args.get(&(canonical, variant.index)).cloned()
            {
                Field {
                    name: arm_name,
                    ty: FieldType::Named(args_name),
                    array_len: None,
                    source: arm_source,
                }
            } else {
                let arm_fields = self.lower_field_list(&variant.fields, role)?;
                Field {
                    name: arm_name,
                    ty: FieldType::Fields(arm_fields),
                    array_len: None,
                    source: arm_source,
                }
            };
            growth::push(&mut arms, arm, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        }
        let fields = vec![
            Field {
                name: String::from("kind"),
                ty: FieldType::Scalar(Scalar::U8),
                array_len: None,
                source: None,
            },
            Field {
                name: String::from("value"),
                ty: FieldType::UnionFields(arms),
                array_len: None,
                source: None,
            },
        ];
        let declaration = Struct {
            name: name.clone(),
            fields,
            source: type_source(self.model, canonical),
            type_id: Some(canonical),
            type_index: self.model.type_index(canonical),
            view: None,
            is_input: role == Role::Input,
        };
        lowering::insert_struct(self, declaration)?;
        Ok(Carrier::Struct(name))
    }
}

/// Converts a primitive into its direct [`Carrier`].
fn primitive_carrier(primitive: Primitive) -> Result<Carrier, LowerError> {
    if primitive == Primitive::Str {
        return Ok(Carrier::Slice);
    }
    if let Some(scalar) = Scalar::of(primitive) {
        return Ok(Carrier::Scalar(scalar));
    }
    if builtins::wide_c_name(primitive).is_some() {
        return Ok(Carrier::Wide(primitive));
    }
    Err(LowerError::Malformed)
}

/// Converts a standalone item carrier into a [`PointerTarget`] for a slice `ptr` field.
fn carrier_pointer_target(carrier: &Carrier) -> Result<PointerTarget, LowerError> {
    match carrier {
        Carrier::Scalar(scalar) => Ok(PointerTarget::Scalar(*scalar)),
        Carrier::Slice => Ok(PointerTarget::Named(String::from("BtSlice"))),
        Carrier::Builtin(builtin) => Ok(PointerTarget::Named(String::from(builtin.c_name()))),
        Carrier::Wide(primitive) => {
            let name = builtins::wide_c_name(*primitive).ok_or(LowerError::Malformed)?;
            Ok(PointerTarget::Named(String::from(name)))
        }
        Carrier::UnitEnum(name) | Carrier::Struct(name) | Carrier::Pointer(name) => {
            Ok(PointerTarget::Named(name.clone()))
        }
        Carrier::Unit | Carrier::Array { elem: _, len: _ } => Err(LowerError::Malformed),
    }
}

/// Optional upstream field name and type id of one data-carrying field.
struct CarriedField<'fields> {
    /// Upstream field name, if named.
    name: Option<&'fields [u8]>,
    /// Field scale-info type id.
    ty: TypeId,
}

/// Collects all data-carrying fields of `fields`.
fn collect_carried_fields<'fields>(
    model: &crate::model::Model<'_>,
    fields: &Fields<'fields>,
) -> Result<Vec<CarriedField<'fields>>, LowerError> {
    let mut carried = Vec::new();
    for field in fields {
        let field = field.map_err(|_err| LowerError::Malformed)?;
        if model.type_carries_data(field.ty).map_err(|_err| LowerError::Malformed)? {
            carried.push(CarriedField { name: field.name, ty: field.ty });
        }
    }
    Ok(carried)
}

/// Formats a human-readable source string for `canonical` used in collision diagnostics.
pub(crate) fn type_source(model: &crate::model::Model<'_>, canonical: TypeId) -> String {
    match model.type_by_id(canonical) {
        Some(ty) if !ty.path.is_empty() => lowering::rendered_path(&ty.path),
        Some(_) | None => format!("type.{}", cast::widen_u32_to_usize(canonical.get())),
    }
}
