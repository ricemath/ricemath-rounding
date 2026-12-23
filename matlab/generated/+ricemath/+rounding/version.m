function v = version()
% VERSION Version text of the ricemath-rounding library.
%   v = ricemath.rounding.version()
%
%   Outputs
%     v: version text of Cargo.toml
%
%   Copyright (c) 2026 Kevin J. Rice
    v = ricemath_rounding_call('version');
end
