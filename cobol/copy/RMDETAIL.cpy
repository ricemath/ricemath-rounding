      *> struct rm_rounding_detail: 4 + 32 + 80 = 116 bytes, no padding.
      *> The text fields end with a zero byte. Success clears all fields.
       01  RM-DETAIL.
           05  RM-DETAIL-KIND         USAGE BINARY-LONG SIGNED.
           05  RM-DETAIL-ARGUMENT     PIC X(32).
           05  RM-DETAIL-REASON       PIC X(80).
