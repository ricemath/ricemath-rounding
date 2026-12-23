function varargout = ricemath_rounding_call(name, varargin)
    % RICEMATH_ROUNDING_CALL Check the arguments and call the MEX gateway.
    %   out = ricemath_rounding_call(name, ...) is used by ricemath.rounding wrappers.
    %   All numbers come from the C library; this function only checks classes.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    nargs = numel(varargin);
    for k = 1:nargs
        if ~isnumeric(varargin{k}) || ~isreal(varargin{k})
            error('ricemath:rounding:input', 'argument %d must be a real numeric array', k);
        end
    end
    if strcmp(name, 'divide_rounded')
        varargin(1:2) = cellfun(@int64, varargin(1:2), 'UniformOutput', false);
        varargin(3) = {double(varargin{3})};
    elseif nargs > 0
        if ~isa(varargin{1}, 'single')
            varargin{1} = double(varargin{1});
        end
        varargin(2:nargs) = cellfun(@double, varargin(2:nargs), 'UniformOutput', false);
    end
    [varargout{1:max(nargout, 1)}] = ricemath_rounding_mex(name, varargin{:});
end
