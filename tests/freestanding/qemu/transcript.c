#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <qemu-plugin.h>

QEMU_PLUGIN_EXPORT int qemu_plugin_version = QEMU_PLUGIN_VERSION;

typedef struct {
    uint32_t start;
    uint32_t end;
    bool exported;
    bool executed;
    char *name;
} Function;

typedef struct {
    const char *operation;
    uint32_t sp;
    uint32_t low;
    uint32_t return_pc;
    uint64_t first_instruction;
    uint64_t sequence;
} Call;

typedef struct {
    char *operation;
    char *name;
    GByteArray *bytes;
} Pattern;

static GArray *functions;
static GArray *calls;
static GArray *patterns;
static GHashTable *callsites;
static GByteArray *register_bytes;
static GByteArray *stack_bytes;
static struct qemu_plugin_register *sp_register;
static struct qemu_plugin_register *lr_register;
static struct qemu_plugin_scoreboard *board;
typedef struct {
    uint64_t retired;
    uint64_t previous_pc;
} Counters;

static qemu_plugin_u64 retired;
static qemu_plugin_u64 previous_pc;
static uint32_t stack_limit;
static uint32_t stack_top;
static uint64_t sequence;
static FILE *output;
static csh thumb;
static bool sample_all;

static void fail(const char *reason) {
    fprintf(stderr, "Metal transcript: %s\n", reason);
    abort();
}

static uint32_t read_register(struct qemu_plugin_register *reg) {
    g_byte_array_set_size(register_bytes, 0);
    if (!qemu_plugin_read_register(reg, register_bytes) || register_bytes->len != 4)
        fail("could not read a Cortex-M register");
    uint32_t word;
    memcpy(&word, register_bytes->data, sizeof(word));
    return GUINT32_FROM_LE(word);
}

static void init(qemu_plugin_id_t id, unsigned int cpu) {
    (void)id;
    if (cpu != 0) fail("the instrument requires exactly one Cortex-M CPU");
    GArray *regs = qemu_plugin_get_registers();
    for (guint i = 0; i < regs->len; ++i) {
        qemu_plugin_reg_descriptor reg = g_array_index(regs, qemu_plugin_reg_descriptor, i);
        if (strcmp(reg.name, "sp") == 0 || strcmp(reg.name, "r13") == 0)
            sp_register = reg.handle;
        if (strcmp(reg.name, "lr") == 0 || strcmp(reg.name, "r14") == 0)
            lr_register = reg.handle;
    }
    g_array_free(regs, true);
    if (!sp_register || !lr_register) fail("SP or LR is missing");
}

static Function *function_at(uint32_t pc) {
    guint first = 0;
    guint last = functions->len;
    while (first < last) {
        guint mid = first + (last - first) / 2;
        Function *fn = &g_array_index(functions, Function, mid);
        if (pc < fn->start) last = mid;
        else if (pc >= fn->end) first = mid + 1;
        else return fn;
    }
    return NULL;
}

static void lower_stack(uint32_t address) {
    Call *call = &g_array_index(calls, Call, calls->len - 1);
    if (address < call->low) call->low = address;
}

static void observe_sp(unsigned int cpu, void *unused) {
    (void)cpu;
    (void)unused;
    if (calls->len) lower_stack(read_register(sp_register));
}

static void observe_store(unsigned int cpu, qemu_plugin_meminfo_t info, uint64_t address, void *unused) {
    (void)cpu;
    (void)info;
    (void)unused;
    if (calls->len && address >= stack_limit && address < stack_top)
        lower_stack((uint32_t)address);
}

static void residues(const Call *call) {
    if (call->sp == call->low || patterns->len == 0) return;
    bool loaded = false;
    size_t extent = call->sp - call->low;
    for (guint i = 0; i < patterns->len; ++i) {
        Pattern *pattern = &g_array_index(patterns, Pattern, i);
        if (strcmp(pattern->operation, call->operation) != 0 ||
            pattern->bytes->len > extent)
            continue;
        if (!loaded) {
            if (!qemu_plugin_read_memory_vaddr(call->low, stack_bytes, extent))
                fail("could not read returned stack");
            loaded = true;
        }
        for (size_t j = 0; j <= extent - pattern->bytes->len; ++j) {
            if (memcmp(stack_bytes->data + j, pattern->bytes->data, pattern->bytes->len) == 0)
                fprintf(output, "residue\t%" PRIu64 "\t%s\t%" PRIu32 "\n",
                        call->sequence, pattern->name, call->sp - (call->low + (uint32_t)j));
        }
    }
}

static void boundary(unsigned int cpu, void *userdata) {
    uint32_t pc = (uint32_t)(uintptr_t)userdata;
    Function *function = function_at(pc);
    if (function) function->executed = true;
    bool entry = function && function->exported && function->start == pc;
    if (!entry && calls->len == 0) return;

    uint32_t sp = read_register(sp_register);
    if (calls->len) {
        lower_stack(sp);
        while (calls->len) {
            Call *call = &g_array_index(calls, Call, calls->len - 1);
            if (pc != call->return_pc || sp != call->sp) break;
            if (call->low < stack_limit) fail("call crossed the configured stack limit");
            fprintf(output, "return\t%" PRIu64 "\t%" PRIu64 "\t%" PRIu32 "\n",
                    call->sequence, qemu_plugin_u64_get(retired, cpu) - call->first_instruction,
                    call->sp - call->low);
            residues(call);
            uint32_t low = call->low;
            g_array_set_size(calls, calls->len - 1);
            if (calls->len) lower_stack(low);
        }
    }

    if (entry) {
        const char *operation = function->name;
        if (strchr(operation, '|')) {
            uint32_t site = (uint32_t)qemu_plugin_u64_get(previous_pc, cpu);
            operation = g_hash_table_lookup(callsites, GUINT_TO_POINTER(site));
            bool matched = false;
            if (operation) {
                const char *name = function->name;
                size_t length = strlen(operation);
                while (name) {
                    if (strncmp(name, operation, length) == 0 &&
                        (name[length] == '|' || name[length] == '\0'))
                        matched = true;
                    name = strchr(name, '|');
                    if (name) ++name;
                }
            }
            if (!matched) {
                fprintf(stderr, "entry 0x%08" PRIx32 " from 0x%08" PRIx32 ": %s\n",
                        pc, site, function->name);
                fail("aliased export has no matching callsite relocation");
            }
        }
        if (sp < stack_limit || sp > stack_top) fail("entry SP is outside the configured stack");
        Call call = {
            .operation = operation, .sp = sp, .low = sp,
            .return_pc = read_register(lr_register) & ~UINT32_C(1),
            .first_instruction = qemu_plugin_u64_get(retired, cpu),
            .sequence = ++sequence,
        };
        fprintf(output, "call\t%" PRIu64 "\t%s\n", call.sequence, operation);
        g_array_append_val(calls, call);
    }
}

static void mark_executed(unsigned int cpu, void *userdata) {
    (void)cpu;
    ((Function *)userdata)->executed = true;
}

static bool writes_sp(const struct qemu_plugin_insn *instruction, uint32_t pc) {
    uint8_t bytes[4];
    size_t length = qemu_plugin_insn_data(instruction, bytes, sizeof(bytes));
    cs_insn *decoded;
    if (cs_disasm(thumb, bytes, length, pc, 1, &decoded) != 1)
        return true;
    cs_regs reads, writes;
    uint8_t read_count, write_count;
    bool sample = cs_regs_access(thumb, decoded, reads, &read_count, writes, &write_count) != CS_ERR_OK;
    if (!sample) {
        for (uint8_t i = 0; i < write_count; ++i)
            if (writes[i] == ARM_REG_SP) sample = true;
        const cs_arm *arm = &decoded->detail->arm;
        for (uint8_t i = 0; i < arm->op_count; ++i) {
            const cs_arm_op *operand = &arm->operands[i];
            if (operand->type == ARM_OP_REG && operand->reg == ARM_REG_SP &&
                ((operand->access & CS_AC_WRITE) || arm->writeback))
                sample = true;
            if (operand->type == ARM_OP_MEM && operand->mem.base == ARM_REG_SP && arm->writeback)
                sample = true;
        }
        switch (decoded->id) {
        case ARM_INS_PUSH:
        case ARM_INS_POP:
        case ARM_INS_VPUSH:
        case ARM_INS_VPOP:
        case ARM_INS_MSR:
            sample = true;
            break;
        }
    }
    cs_free(decoded, 1);
    return sample;
}

static void translate(qemu_plugin_id_t id, struct qemu_plugin_tb *tb) {
    (void)id;
    size_t count = qemu_plugin_tb_n_insns(tb);
    bool sample = false;
    Function *prior = NULL;
    for (size_t i = 0; i < count; ++i) {
        struct qemu_plugin_insn *insn = qemu_plugin_tb_get_insn(tb, i);
        uint32_t pc = (uint32_t)qemu_plugin_insn_vaddr(insn);
        Function *fn = function_at(pc);
        if (i == 0 || (fn && fn->exported && fn->start == pc)) {
            qemu_plugin_register_vcpu_insn_exec_cb(insn, boundary, QEMU_PLUGIN_CB_R_REGS,
                                                  (void *)(uintptr_t)pc);
        } else {
            if (sample_all || sample)
                qemu_plugin_register_vcpu_insn_exec_cb(insn, observe_sp, QEMU_PLUGIN_CB_R_REGS, NULL);
            if (fn && fn != prior)
                qemu_plugin_register_vcpu_insn_exec_cb(insn, mark_executed, QEMU_PLUGIN_CB_NO_REGS, fn);
        }
        qemu_plugin_register_vcpu_insn_exec_inline_per_vcpu(insn, QEMU_PLUGIN_INLINE_ADD_U64, retired, 1);
        qemu_plugin_register_vcpu_insn_exec_inline_per_vcpu(insn, QEMU_PLUGIN_INLINE_STORE_U64, previous_pc, pc);
        qemu_plugin_register_vcpu_mem_cb(insn, observe_store, QEMU_PLUGIN_CB_NO_REGS, QEMU_PLUGIN_MEM_W, NULL);
        sample = writes_sp(insn, pc);
        prior = fn;
    }
}

static void load_symbols(const char *path) {
    FILE *file = fopen(path, "r");
    if (!file) fail("cannot open symbol index");
    char *line = NULL;
    size_t capacity = 0;
    uint32_t previous_end = 0;
    while (getline(&line, &capacity, file) >= 0) {
        uint32_t start, end;
        unsigned exported;
        char name[4096];
        if (sscanf(line, "%" SCNx32 " %" SCNx32 " %u %4095s", &start, &end, &exported, name) != 4 ||
            start < previous_end || start >= end || exported > 1)
            fail("malformed or overlapping symbol ranges");
        Function function = {.start = start, .end = end, .exported = exported, .name = g_strdup(name)};
        g_array_append_val(functions, function);
        previous_end = end;
    }
    free(line);
    fclose(file);
    if (!functions->len) fail("empty symbol index");
}

static void load_callsites(const char *path) {
    FILE *file = fopen(path, "r");
    if (!file) fail("cannot open callsite index");
    uint32_t address;
    char name[4096];
    while (fscanf(file, "%" SCNx32 " %4095s", &address, name) == 2) {
        if (!g_hash_table_insert(callsites, GUINT_TO_POINTER(address), g_strdup(name)))
            fail("duplicate callsite relocation");
    }
    if (!feof(file)) fail("malformed callsite index");
    fclose(file);
}

static void load_patterns(const char *path) {
    FILE *file = fopen(path, "r");
    if (!file) fail("cannot open pattern index");
    char *line = NULL;
    size_t capacity = 0;
    while (getline(&line, &capacity, file) >= 0) {
        char *context = NULL;
        char *operation = strtok_r(line, " \t\r\n", &context);
        char *name = strtok_r(NULL, " \t\r\n", &context);
        char *hex = strtok_r(NULL, " \t\r\n", &context);
        if (!operation || !name || !hex || strlen(hex) < 32 || strlen(hex) % 2 != 0 ||
            strtok_r(NULL, " \t\r\n", &context))
            fail("malformed stack pattern");
        GByteArray *bytes = g_byte_array_new();
        for (size_t i = 0; hex[i]; i += 2) {
            int high = g_ascii_xdigit_value(hex[i]);
            int low = g_ascii_xdigit_value(hex[i + 1]);
            if (high < 0 || low < 0) fail("nonhex stack pattern");
            uint8_t byte = (uint8_t)((high << 4) | low);
            g_byte_array_append(bytes, &byte, 1);
        }
        Pattern pattern = {.operation = g_strdup(operation), .name = g_strdup(name), .bytes = bytes};
        g_array_append_val(patterns, pattern);
    }
    free(line);
    fclose(file);
}

static void finish(qemu_plugin_id_t id, void *unused) {
    (void)id;
    (void)unused;
    if (calls->len) fail("exported call did not return");
    if (!sequence) fail("no exported calls observed");
    for (guint i = 0; i < functions->len; ++i) {
        Function *function = &g_array_index(functions, Function, i);
        if (function->executed) fprintf(output, "executed\t%s\n", function->name);
        g_free(function->name);
    }
    fprintf(output, "total\t%" PRIu64 "\n", qemu_plugin_u64_sum(retired));
    if (fclose(output) != 0) fail("failed to write transcript");
    for (guint i = 0; i < patterns->len; ++i) {
        Pattern *pattern = &g_array_index(patterns, Pattern, i);
        g_free(pattern->operation);
        g_free(pattern->name);
        g_byte_array_unref(pattern->bytes);
    }
    g_hash_table_destroy(callsites);
    g_array_free(patterns, true);
    g_array_free(calls, true);
    g_array_free(functions, true);
    g_byte_array_unref(register_bytes);
    g_byte_array_unref(stack_bytes);
    qemu_plugin_scoreboard_free(board);
    cs_close(&thumb);
}

QEMU_PLUGIN_EXPORT int qemu_plugin_install(qemu_plugin_id_t id, const qemu_info_t *info, int argc, char **argv) {
    if (!info->system_emulation || strcmp(info->target_name, "arm") != 0)
        fail("the transcript requires an Arm system emulator");
    const char *symbol_path = NULL, *pattern_path = NULL, *output_path = NULL, *callsite_path = NULL;
    for (int i = 0; i < argc; ++i) {
        if (g_str_has_prefix(argv[i], "symbols=")) symbol_path = argv[i] + 8;
        else if (g_str_has_prefix(argv[i], "callsites=")) callsite_path = argv[i] + 10;
        else if (g_str_has_prefix(argv[i], "patterns=")) pattern_path = argv[i] + 9;
        else if (g_str_has_prefix(argv[i], "output=")) output_path = argv[i] + 7;
        else if (g_str_has_prefix(argv[i], "stack-limit=")) stack_limit = (uint32_t)g_ascii_strtoull(argv[i] + 12, NULL, 16);
        else if (g_str_has_prefix(argv[i], "stack-top=")) stack_top = (uint32_t)g_ascii_strtoull(argv[i] + 10, NULL, 16);
        else if (strcmp(argv[i], "sample-all=on") == 0) sample_all = true;
        else fail("unknown argument");
    }
    if (!symbol_path || !output_path || !stack_limit || stack_top <= stack_limit)
        fail("symbols, output, stack-limit and stack-top are required");
    output = fopen(output_path, "w");
    if (!output) fail("cannot create transcript");
    functions = g_array_new(false, false, sizeof(Function));
    calls = g_array_new(false, false, sizeof(Call));
    patterns = g_array_new(false, false, sizeof(Pattern));
    register_bytes = g_byte_array_sized_new(4);
    stack_bytes = g_byte_array_new();
    callsites = g_hash_table_new_full(g_direct_hash, g_direct_equal, NULL, g_free);
    load_symbols(symbol_path);
    if (callsite_path) load_callsites(callsite_path);
    if (pattern_path) load_patterns(pattern_path);
    if (cs_open(CS_ARCH_ARM, CS_MODE_THUMB | CS_MODE_MCLASS, &thumb) != CS_ERR_OK ||
        cs_option(thumb, CS_OPT_DETAIL, CS_OPT_ON) != CS_ERR_OK)
        fail("cannot initialize Thumb disassembly");
    board = qemu_plugin_scoreboard_new(sizeof(Counters));
    retired = qemu_plugin_scoreboard_u64_in_struct(board, Counters, retired);
    previous_pc = qemu_plugin_scoreboard_u64_in_struct(board, Counters, previous_pc);
    qemu_plugin_register_vcpu_init_cb(id, init);
    qemu_plugin_register_vcpu_tb_trans_cb(id, translate);
    qemu_plugin_register_atexit_cb(id, finish, NULL);
    return 0;
}
