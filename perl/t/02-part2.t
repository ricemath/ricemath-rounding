package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;

use Math::RiceMath::Rounding;

# The expected bits come from one run of the Rust core (through the C library of the gate).
my %F64 = (
    round_decimals =>
        [ [ [ 2.675, 2, 1, 1 ], '400570a3d70a3d71' ], [ [ 2.675, 2, 1, 0 ], '40055c28f5c28f5c' ] ],
    round_significant => [
        [ [ 123456.789, 3, 0, 0 ], '40fe078000000000' ],
        [ [ 0.0012345,  2, 1, 1 ], '3f53a92a30553261' ]
    ],
    round_to_multiple =>
        [ [ [ 7.3, 0.5, 0, 0 ], '401e000000000000' ], [ [ -2.5, 2, 1, 0 ], 'c000000000000000' ] ],
);
my %F32 = (
    round_decimals_f32 => [ [ [ 2.675, 2, 1, 1 ], '402b851f' ], [ [ 1.25, 1, 0, 0 ], '3f99999a' ] ],
    round_significant_f32 =>
        [ [ [ 123456.789, 3, 0, 0 ], '47f03c00' ], [ [ 0.0012345, 2, 1, 1 ], '3a9d4952' ] ],
    round_to_multiple_f32 =>
        [ [ [ 7.3, 0.5, 0, 0 ], '40f00000' ], [ [ -2.5, 2, 1, 0 ], 'c0000000' ] ],
);
my %TEXT = (
    write_fixed          => [ [ [ 2.675,     2, 1, 1 ], '2.68' ],    [ [ -0.5, 0, 0, 0 ], '-0' ] ],
    write_scientific     => [ [ [ 12345.678, 3, 0, 0 ], '1.235e4' ], [ [ 5,    0, 0, 0 ], '5e0' ] ],
    write_fixed_f32      => [ [ [ 2.5,       0, 1, 0 ], '3' ],       [ [ 2.5,  1, 0, 0 ], '2.5' ] ],
    write_scientific_f32 => [ [ [ 0.00123,   1, 1, 1 ], '1.2e-3' ],  [ [ 5,    0, 0, 0 ], '5e0' ] ],
    divide_rounded       => [ [ [ 7, 2, 0 ], 4 ], [ [ -7, 2, 1 ], -4 ] ],
);

sub invoke {
    my ( $name, @arg ) = @_;
    my $code = Math::RiceMath::Rounding->can($name) or croak "no sub $name";
    return $code->(@arg);
}

for my $name ( sort keys %F64 ) {
    for my $case ( @{ $F64{$name} } ) {
        is( unpack( 'H*', pack 'd>', invoke( $name, @{ $case->[0] } ) ),
            $case->[1], "$name(@{$case->[0]})" );
    }
}
for my $name ( sort keys %F32 ) {
    for my $case ( @{ $F32{$name} } ) {
        is( unpack( 'H*', pack 'f>', invoke( $name, @{ $case->[0] } ) ),
            $case->[1], "$name(@{$case->[0]})" );
    }
}
for my $name ( sort keys %TEXT ) {
    for my $case ( @{ $TEXT{$name} } ) {
        is( invoke( $name, @{ $case->[0] } ), $case->[1], "$name(@{$case->[0]})" );
    }
}

# The optional last argument of a writer receives the text.
my $slot;
invoke( 'write_fixed', 2.675, 2, 1, 1, \$slot );
is( $slot, '2.68', 'write_fixed fills out' );

# One error case per module: the class and the fields of the C detail.
my @ERROR = (
    [ 'round_decimals',    [ 1, 2, 99, 0 ], 'InvalidInput', 1, 'mode',     'must be from 0 to 6' ],
    [ 'round_significant', [ 1, 0, 0,  0 ], 'InvalidInput', 1, 'figures',  'must be positive' ],
    [ 'write_fixed', [ 1, 2000, 0, 0 ],     'InvalidInput', 1, 'decimals', 'must be at most 1100' ],
    [   'round_to_multiple', [ 1, -1, 0, 0 ],
        'InvalidInput', 1, 'step', 'must be finite and greater than zero'
    ],
    [   'divide_rounded', [ -9_223_372_036_854_775_807 - 1, -1, 0 ],
        'Overflow',       3,
        'divide_rounded', 'the value does not fit'
    ],
);
for my $case (@ERROR) {
    my ( $name, $arg, $class, $status, $field, $reason ) = @{$case};
    my $err = dies { invoke( $name, @{$arg} ) };
    isa_ok( $err, ["Math::RiceMath::Rounding::Error::$class"], "$name class" );
    isa_ok( $err, ['Math::RiceMath::Rounding::Error'],         "$name base class" );
    is( [ $err->status, $err->kind, $err->kind_name, $err->field, $err->reason ],
        [ $status,      $status,    $class,          $field,      $reason ],
        "$name fields"
    );
    like( "$err", qr{\Q$field\E}xms, "$name stringifies" );
}

# The function with a wrong number of arguments dies.
ok( dies { invoke( 'round_decimals', 1, 2 ) }, 'wrong argument count dies' );

# A missing library names both places.
{
    local $ENV{RICEMATH_ROUNDING_LIB} = '/nonexistent/lib.so';
    my $err = dies { Math::RiceMath::Rounding::FFI::library_path('/nonexistent/root') };
    isa_ok( $err, ['Math::RiceMath::Rounding::Error::LibraryNotFound'], 'LibraryNotFound' );
    like( "$err", qr{RICEMATH_ROUNDING_LIB}xms,     'names the variable' );
    like( "$err", qr{libricemath_rounding_capi}xms, 'names the default path' );
}

# Every name of @EXPORT_OK has POD.
open my $fh, '<', 'perl/lib/Math/RiceMath/Rounding.pm' or croak "cannot open: $!";
my $source = do { local $/ = undef; <$fh> };
close $fh or croak "cannot close: $!";
my %pod = map { ( $_ => 1 ) } $source =~ m{^=item \s+ (\w+)}xmsg;
ok( scalar @Math::RiceMath::Rounding::EXPORT_OK, 'EXPORT_OK is filled' );
for my $name (@Math::RiceMath::Rounding::EXPORT_OK) {
    ok( $pod{$name}, "POD for $name" );
}
is( scalar @Math::RiceMath::Rounding::EXPORT_OK, 11, 'eleven exported names' );

done_testing;

1;
