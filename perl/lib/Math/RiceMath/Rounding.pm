package Math::RiceMath::Rounding;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Rounding::Error;
use Math::RiceMath::Rounding::FFI;

our $VERSION = '0.1.0';

# One line per function: name, C name, [ argument name, C type ]..., kind of result.
my @TABLE = (
    [   'round_decimals', 'round_decimals', 'double',
        [ [ x => 'F' ], [ decimals => 'sint32' ], [ mode => 'sint32' ], [ reading => 'sint32' ] ]
    ],
    [   'round_significant', 'round_significant', 'double',
        [ [ x => 'F' ], [ figures => 'uint32' ], [ mode => 'sint32' ], [ reading => 'sint32' ] ]
    ],
    [   'round_to_multiple', 'round_to_multiple', 'double',
        [ [ x => 'F' ], [ step => 'F' ], [ mode => 'sint32' ], [ reading => 'sint32' ] ]
    ],
    [   'write_fixed', 'write_fixed', 'text',
        [ [ x => 'F' ], [ decimals => 'uint32' ], [ mode => 'sint32' ], [ reading => 'sint32' ] ]
    ],
    [   'write_scientific', 'write_scientific', 'text',
        [ [ x => 'F' ], [ decimals => 'uint32' ], [ mode => 'sint32' ], [ reading => 'sint32' ] ]
    ],
    [   'divide_rounded', 'divide_rounded',
        'int64',          [ [ a => 'sint64' ], [ b => 'sint64' ], [ mode => 'sint32' ] ]
    ],
);

my %CLASS_OF = Math::RiceMath::Rounding::Error->kind_names;
my %FLOAT_OF = ( F => { q{} => 'double', _f32 => 'float' } );

sub _throw_status {
    my ( $status, $detail ) = @_;
    my $kind  = $detail->kind || $status;
    my $name  = $CLASS_OF{$kind} // 'Internal';
    my $class = "Math::RiceMath::Rounding::Error::$name";
    return $class->throw(
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        field     => _text( $detail->argument ),
        reason    => _text( $detail->reason ),
    );
}

sub _text {
    my ($raw) = @_;
    $raw =~ s{\0.*}{}xms;
    return $raw;
}

sub _run_scalar {
    my ( $function, $ctype, @arg ) = @_;
    my $detail = Math::RiceMath::Rounding::FFI::new_detail();
    my $out    = 0;
    my $status = $function->( @arg, \$out, $detail );
    _throw_status( $status, $detail ) if $status;
    return $out;
}

sub _run_text {
    my ( $function, $out_ref, @arg ) = @_;
    my $detail = Math::RiceMath::Rounding::FFI::new_detail();
    my $needed = 0;
    my $status = $function->( @arg, 0, 0, \$needed, $detail );
    _throw_status( $status, $detail ) if $status;
    my $buffer = "\0" x ( $needed || 1 );
    my ( $pointer, $size ) = scalar_to_buffer($buffer);
    $status = $function->( @arg, $pointer, $size, \$needed, $detail );
    _throw_status( $status, $detail ) if $status;
    my $text = substr $buffer, 0, $needed;
    ${$out_ref} = $text if $out_ref;
    return $text;
}

sub _make_sub {
    my ( $c_name, $kind, $types, $names ) = @_;
    my $ffi = Math::RiceMath::Rounding::FFI::ffi();
    my @in  = @{$types};
    my $function;
    if ( $kind eq 'text' ) {
        $function = $ffi->function(
            $c_name => [ @in, 'opaque', 'size_t', 'size_t*', 'detail_p' ] => 'sint32' );
        return sub {
            my @arg = @_;
            my $out = @arg > @in ? pop @arg : undef;
            croak "expected @{$names}" if @arg != @in;
            return _run_text( $function, $out, @arg );
        };
    }
    my $out_type = $kind eq 'int64' ? 'sint64' : $types->[0];
    $function = $ffi->function( $c_name => [ @in, "${out_type}*", 'detail_p' ] => 'sint32' );
    return sub {
        my @arg = @_;
        croak "expected @{$names}" if @arg != @in;
        return _run_scalar( $function, $out_type, @arg );
    };
}

sub _install {
    my ( $name, $c_name, $kind, $spec ) = @_;
    my @float = $kind eq 'int64' ? (q{}) : ( q{}, '_f32' );
    for my $suffix (@float) {
        my @types = map { $_->[1] eq 'F' ? $FLOAT_OF{F}{$suffix} : $_->[1] } @{$spec};
        my @names = map { $_->[0] } @{$spec};
        my $maker = $kind eq 'text' ? 'text' : $kind;
        my $code  = _lazy( "rm_rounding_$c_name$suffix", $maker, \@types, \@names );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install the subs of the table
        no strict 'refs';
        *{ __PACKAGE__ . q{::} . $name . $suffix } = $code;
        push @Math::RiceMath::Rounding::EXPORT_OK, $name . $suffix;
    }
    return;
}

# Bind the C function on the first call, so that loading the module needs no library.
sub _lazy {
    my @spec = @_;
    my $real;
    return sub {
        $real ||= _make_sub(@spec);
        return $real->(@_);
    };
}

our @EXPORT_OK;
_install( @{$_}[ 0, 1, 2 ], $_->[3] ) for @TABLE;

1;

__END__

=head1 NAME

Math::RiceMath::Rounding - Perl binding of the RiceMath rounding C library

=head1 SYNOPSIS

    use Math::RiceMath::Rounding;
    print $Math::RiceMath::Rounding::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the rounding crate with FFI::Platypus.
Later versions add the functions.

=head1 FUNCTIONS

Mode is an integer from 0 to 6 and reading is 0 or 1, as in the C API.
Each function with an F<_f32> twin has the same arguments in C float.

=over

=item round_decimals

round_decimals(x, decimals, mode, reading) rounds x to decimal places.

=item round_decimals_f32

The C float form of round_decimals.

=item round_significant

round_significant(x, figures, mode, reading) rounds x to significant digits.

=item round_significant_f32

The C float form of round_significant.

=item round_to_multiple

round_to_multiple(x, step, mode, reading) rounds x to a multiple of step.

=item round_to_multiple_f32

The C float form of round_to_multiple.

=item write_fixed

write_fixed(x, decimals, mode, reading, [out]) returns fixed text.
An optional scalar reference in out also receives the text.

=item write_fixed_f32

The C float form of write_fixed.

=item write_scientific

write_scientific(x, decimals, mode, reading, [out]) returns scientific text.
An optional scalar reference in out also receives the text.

=item write_scientific_f32

The C float form of write_scientific.

=item divide_rounded

divide_rounded(a, b, mode) returns the integer quotient of a and b, rounded by mode.

=back

=head1 ERRORS

A non-zero C status throws an object of a subclass of
Math::RiceMath::Rounding::Error: InvalidInput, Length, Overflow, NullPointer
or Internal.
Its fields come from the C detail.
A missing C library throws Math::RiceMath::Rounding::Error::LibraryNotFound.

=head1 LICENSE

MIT OR Apache-2.0

=cut
