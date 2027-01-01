#ifndef KRIV_RUNTIME_H
#define KRIV_RUNTIME_H

#include <stdint.h>
#include <stddef.h>
#include <setjmp.h>

/* Every Kriv value is a tagged 16-byte cell. Heap values hold a pointer in payload. */
typedef struct { int64_t tag; int64_t payload; } KVal;

enum {
  K_NULL = 0,
  K_BOOL = 1,
  K_INT = 2,
  K_STR = 3,
  K_LIST = 4,
  K_MAP = 5,
  K_STRUCT = 6,
  K_VARIANT = 7,
  K_TCP = 8,
  K_BOX = 9,
  K_CLOSURE = 10,
  K_FLOAT = 11
};

static inline KVal KNull(void) { KVal v; v.tag = K_NULL; v.payload = 0; return v; }
static inline KVal KBool(int b) { KVal v; v.tag = K_BOOL; v.payload = b ? 1 : 0; return v; }
static inline KVal KInt(int64_t i) { KVal v; v.tag = K_INT; v.payload = i; return v; }
static inline KVal KFloatBits(int64_t bits) { KVal v; v.tag = K_FLOAT; v.payload = bits; return v; }
static inline int64_t k_i(KVal v) { return v.payload; }
static inline int k_b(KVal v) { return v.payload != 0; }

/* Frame temporary list: every owned reference in a frame is kept here and released at exit. */
typedef struct { KVal* data; size_t len; size_t cap; } KTemps;

KVal kriv_keep(KTemps* t, KVal v);
void kriv_temps_release(KTemps* t);
KVal kriv_retain(KVal v);

/* Constructors */
KVal kriv_str_lit(const char* utf8);
KVal kriv_list_new(int64_t n, const KVal* items);
KVal kriv_map_new(int64_t n, const KVal* keys, const KVal* vals);
KVal kriv_struct_new(int32_t type_id, int64_t n, const KVal* fields);
KVal kriv_variant_new(int32_t type_id, int32_t variant, int64_t n, const KVal* fields);

/* Int helpers */
KVal kriv_int_add(KVal a, KVal b);
KVal kriv_int_sub(KVal a, KVal b);
KVal kriv_int_mul(KVal a, KVal b);
KVal kriv_int_neg(KVal a);
KVal kriv_int_div(KVal a, KVal b, int32_t line);
KVal kriv_int_mod(KVal a, KVal b, int32_t line);
KVal kriv_min(KVal a, KVal b);
KVal kriv_max(KVal a, KVal b);
KVal kriv_str_cmp(KVal a, KVal b);

/* Strings */
KVal kriv_str_concat(KVal a, KVal b);
KVal kriv_str_index(KVal s, KVal i, int32_t line);
KVal kriv_str_slice(KVal s, KVal a, KVal b, int32_t line);
KVal kriv_str_contains(KVal s, KVal sub);
KVal kriv_str_starts_with(KVal s, KVal pre);
KVal kriv_str_ends_with(KVal s, KVal suf);
KVal kriv_str_index_of(KVal s, KVal sub);
KVal kriv_str_split(KVal s, KVal sep, int32_t line);
KVal kriv_str_trim(KVal s);
KVal kriv_str_to_lower(KVal s);
KVal kriv_str_to_upper(KVal s);
KVal kriv_str_len(KVal s);
KVal kriv_str_from_int(KVal n);
KVal kriv_str_parse_int(KVal s);
KVal kriv_str_from_float(KVal x);
KVal kriv_str_parse_float(KVal s);
KVal kriv_str_from_code_point(KVal code, int32_t line);
KVal kriv_str_is_digit(KVal s);
KVal kriv_str_is_alpha(KVal s);
KVal kriv_str_is_alphanumeric(KVal s);
KVal kriv_str_is_space(KVal s);
KVal kriv_str_is_upper(KVal s);
KVal kriv_str_is_lower(KVal s);
KVal kriv_str_code_point(KVal s, KVal i, int32_t line);

/* Float operations and math helpers */
KVal kriv_float_add(KVal a, KVal b, int32_t line);
KVal kriv_float_sub(KVal a, KVal b, int32_t line);
KVal kriv_float_mul(KVal a, KVal b, int32_t line);
KVal kriv_float_div(KVal a, KVal b, int32_t line);
KVal kriv_float_neg(KVal a);
KVal kriv_float_lt(KVal a, KVal b);
KVal kriv_float_le(KVal a, KVal b);
KVal kriv_float_gt(KVal a, KVal b);
KVal kriv_float_ge(KVal a, KVal b);
int32_t kriv_float_pat(KVal v, int64_t bits);
KVal kriv_math_abs(KVal x);
KVal kriv_math_floor(KVal x);
KVal kriv_math_ceil(KVal x);
KVal kriv_math_round(KVal x);
KVal kriv_math_sqrt(KVal x, int32_t line);
KVal kriv_math_pow(KVal x, KVal y, int32_t line);
KVal kriv_math_min(KVal a, KVal b);
KVal kriv_math_max(KVal a, KVal b);
KVal kriv_math_to_float(KVal n);
KVal kriv_math_to_int(KVal x, int32_t line);

/* Lists */
KVal kriv_list_len(KVal l);
KVal kriv_list_get(KVal l, KVal i, int32_t line);
void kriv_list_set(KVal l, KVal i, KVal v, int32_t line);
void kriv_list_push(KVal l, KVal v);
KVal kriv_list_pop(KVal l, int32_t line);
void kriv_list_insert(KVal l, KVal i, KVal v, int32_t line);
KVal kriv_list_remove(KVal l, KVal i, int32_t line);
void kriv_list_sort_int(KVal l);
void kriv_list_sort_str(KVal l);
void kriv_list_sort_float(KVal l);
KVal kriv_list_join(KVal l, KVal sep);
void kriv_list_sort_by(KVal l, KVal cmp, int32_t line);
KVal kriv_list_map(KVal l, KVal f, int32_t line);
KVal kriv_list_filter(KVal l, KVal f, int32_t line);
KVal kriv_list_fold(KVal l, KVal init, KVal f, int32_t line);

/* Maps */
KVal kriv_map_len(KVal m);
KVal kriv_map_get(KVal m, KVal k);
void kriv_map_set(KVal m, KVal k, KVal v);
KVal kriv_map_has(KVal m, KVal k);
KVal kriv_map_remove(KVal m, KVal k);
KVal kriv_map_keys(KVal m);

/* Structs and unions */
KVal kriv_struct_get(KVal s, int32_t idx);
void kriv_struct_set(KVal s, int32_t idx, KVal v);
KVal kriv_variant_get(KVal v, int32_t idx);
int32_t kriv_variant_tag(KVal v);

/* Function values: capture cells and closures */
typedef KVal (*KClosureFn)(const KVal* env, const KVal* args);
KVal kriv_box_new(KVal v);
KVal kriv_box_get(KVal b);
void kriv_box_set(KVal b, KVal v);
KVal kriv_closure_new(KClosureFn f, int64_t n, const KVal* env);
KVal kriv_call_closure(KVal c, int64_t n, const KVal* args);

/* Equality (may raise KRV-R009 on cycles) */
KVal kriv_equal(KVal a, KVal b, int32_t line);

/* JSON */
KVal kriv_json_parse(KVal text, int32_t line);
KVal kriv_json_parse_v1(KVal text, int32_t line);
KVal kriv_json_stringify(KVal v, KVal indent, int32_t line);

/* World capabilities: real providers in build/run builds, fake providers in test builds */
void kriv_console_print(KVal text);
KVal kriv_fs_read_text(KVal path, int32_t line);
void kriv_fs_write_text(KVal path, KVal text, int32_t line);
KVal kriv_fs_exists(KVal path, int32_t line);
KVal kriv_fs_list(KVal dir, int32_t line);
KVal kriv_http_request(KVal req, int32_t line);
KVal kriv_time_now_ms(void);
void kriv_time_sleep(KVal ms, int32_t line);
KVal kriv_random_int(KVal n, int32_t line);
KVal kriv_net_connect(KVal host, KVal port, int32_t line);
void kriv_tcp_send(KVal tcp, KVal text, int32_t line);
KVal kriv_tcp_recv_line(KVal tcp, int32_t line);
void kriv_tcp_close(KVal tcp, int32_t line);

/* Fake test setup: exported by the fake runtime only */
void kriv_fake_clock(KVal ms, int32_t line);
void kriv_fake_seed(KVal seed, int32_t line);
void kriv_fake_file(KVal path, KVal text, int32_t line);
void kriv_fake_missing_file(KVal path, int32_t line);
void kriv_fake_http(KVal method, KVal url, KVal status, KVal body, int32_t line);
KVal kriv_fake_output(void);
KVal kriv_fake_requests(void);
KVal kriv_fake_sleeps(void);
void kriv_fake_random(KVal values, int32_t line);
KVal kriv_fake_random_calls(void);

/* Failures and frames */
void kriv_enter(const char* fn);
void kriv_leave(void);
void kriv_fail_msg(KVal msg, int32_t line);
void kriv_push_handler(void* jb);
void kriv_pop_handler(void);

/* Program type table (defined by generated C) */
typedef struct KTypeInfo {
  int32_t type_id;
  const char* name;
  int32_t nfields;
  const char* const* fields;
  int32_t nvariants;
  const char* const* variants;
  const int32_t* variant_payload_kinds; /* 0 unit, 1 tuple, 2 named */
  const int32_t* variant_nfields;
  const char* const* const* variant_fields;
} KTypeInfo;

typedef struct {
  int32_t ntypes;
  const KTypeInfo* types;
} KProgramInfo;

extern const KProgramInfo kriv_program_info;

/* Test harness */
typedef struct {
  const char* name;
  const char* file;
  int32_t line;
  void (*fn)(void);
} KTestDesc;

void kriv_test_add_meta(int32_t idx, const char* name, const char* file, int32_t line);
void kriv_test_prepare(void);
void kriv_test_pass(int32_t pass, int32_t idx);
void kriv_test_error(int32_t pass, int32_t idx);
int32_t kriv_test_report(int32_t json);
int32_t kriv_run_tests(const KTestDesc* tests, int32_t count, int32_t json);
int32_t kriv_report_runtime_error(void);

void kriv_t_expect_bool(KVal b, int32_t line);
void kriv_t_expect_eq(KVal actual, KVal expected, int32_t line);
void kriv_t_expect_ne(KVal actual, KVal expected, int32_t line);
void kriv_t_fail_none(KVal actual, int32_t line, const char* expected_msg);
void kriv_t_check_fail(int32_t line, const char* expected_msg);

#endif
