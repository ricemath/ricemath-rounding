/* Made by tools/gen_php.py from capi/include/ricemath_rounding.h. Do not edit. */
typedef struct rm_rounding_detail {
    int32_t kind;
    uint8_t argument[32];
    uint8_t reason[80];
} rm_rounding_detail;

int32_t rm_rounding_round_decimals(double x, int32_t decimals, int32_t mode, int32_t reading, double * out, rm_rounding_detail * info);
int32_t rm_rounding_round_decimals_f32(float x, int32_t decimals, int32_t mode, int32_t reading, float * out, rm_rounding_detail * info);
int32_t rm_rounding_round_significant(double x, uint32_t figures, int32_t mode, int32_t reading, double * out, rm_rounding_detail * info);
int32_t rm_rounding_round_significant_f32(float x, uint32_t figures, int32_t mode, int32_t reading, float * out, rm_rounding_detail * info);
int32_t rm_rounding_round_to_multiple(double x, double step, int32_t mode, int32_t reading, double * out, rm_rounding_detail * info);
int32_t rm_rounding_round_to_multiple_f32(float x, float step, int32_t mode, int32_t reading, float * out, rm_rounding_detail * info);
int32_t rm_rounding_write_fixed(double x, uint32_t decimals, int32_t mode, int32_t reading, uint8_t * out, size_t capacity, size_t * needed, rm_rounding_detail * info);
int32_t rm_rounding_write_fixed_f32(float x, uint32_t decimals, int32_t mode, int32_t reading, uint8_t * out, size_t capacity, size_t * needed, rm_rounding_detail * info);
int32_t rm_rounding_write_scientific(double x, uint32_t decimals, int32_t mode, int32_t reading, uint8_t * out, size_t capacity, size_t * needed, rm_rounding_detail * info);
int32_t rm_rounding_write_scientific_f32(float x, uint32_t decimals, int32_t mode, int32_t reading, uint8_t * out, size_t capacity, size_t * needed, rm_rounding_detail * info);
int32_t rm_rounding_divide_rounded(int64_t a, int64_t b, int32_t mode, int64_t * out, rm_rounding_detail * info);
