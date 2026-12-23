/* Compare both Java float text overloads with the C library. */
#include "ricemath_rounding.h"
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    const float inputs[] = {0.0f, -0.0f, 2.675f, -1.25f, 0x1p-149f,
        0x1.fffffep127f, 9.99f};
    const uint32_t counts[] = {0, 2, 1100};
    for (size_t i = 0; i < sizeof inputs / sizeof inputs[0]; ++i) {
        uint32_t bits = 0;
        memcpy(&bits, &inputs[i], sizeof bits);
        for (size_t j = 0; j < sizeof counts / sizeof counts[0]; ++j) {
            for (int32_t mode = 0; mode < 7; ++mode) {
                for (int32_t reading = 0; reading < 2; ++reading) {
                    for (int scientific = 0; scientific < 2; ++scientific) {
                        uint8_t text[2048];
                        size_t needed = 0;
                        rm_rounding_detail detail = {0};
                        int32_t status = scientific
                            ? rm_rounding_write_scientific_f32(inputs[i], counts[j], mode,
                                reading, text, sizeof text, &needed, &detail)
                            : rm_rounding_write_fixed_f32(inputs[i], counts[j], mode,
                                reading, text, sizeof text, &needed, &detail);
                        if (status != 0) {
                            return 1;
                        }
                        printf("%d\t%" PRIu32 "\t%" PRIu32 "\t%" PRId32 "\t%" PRId32 "\t",
                            scientific, bits, counts[j], mode, reading);
                        if (fwrite(text, 1, needed, stdout) != needed || putchar('\n') == EOF) {
                            return 1;
                        }
                    }
                }
            }
        }
    }
    return 0;
}
