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
    if nargout < 2
        [varargout{1:max(nargout, 1)}] = ricemath_rounding_mex(name, varargin{:});
        return
    end
    try
        varargout{1} = ricemath_rounding_mex(name, varargin{:});
        varargout{2} = [];
    catch caught
        err = status_struct(caught);
        if isempty(err)
            rethrow(caught);
        end
        varargout{1} = [];
        varargout{2} = err;
    end
end

function err = status_struct(caught)
    % STATUS_STRUCT The err struct of a C status error, or [] for any other error.
    kinds = {'input', 'length', 'overflow', 'null', 'internal'};
    err = [];
    parts = regexp(caught.identifier, '^ricemath:rounding:(\w+)$', 'tokens', 'once');
    % Octave puts the name of the MEX file before the message; MATLAB does not.
    pattern = '^(?:ricemath_rounding_mex: )?([^:]*): (.*)$';
    detail = regexp(caught.message, pattern, 'tokens', 'once');
    if isempty(parts) || isempty(detail) || ~any(strcmp(parts{1}, kinds))
        return
    end
    err = struct('status', find(strcmp(parts{1}, kinds)), 'kind_name', parts{1}, ...
                 'message', [detail{1} ': ' detail{2}], 'argument', detail{1}, 'reason', detail{2});
end
