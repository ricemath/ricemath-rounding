package Math::RiceMath::Rounding::Error;

use strict;
use warnings;

use Carp qw(croak);

use overload
    q{""}    => sub { return $_[0]->message },
    fallback => 1;

our $VERSION = '0.0.0';

my %KIND_NAME = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

sub kind_names { return %KIND_NAME }

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    croak $class->new(%arg);
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $field = defined $self->{field} && length $self->{field} ? " ($self->{field})" : q{};
    return "$self->{kind_name}$field: " . ( $self->{reason} // q{} );
}

# One read accessor per field and one subclass per C kind, made from lists.
## no critic (TestingAndDebugging::ProhibitNoStrict) -- install subs and @ISA by name
no strict 'refs';
for my $field (qw(status kind kind_name field reason position)) {
    *{ __PACKAGE__ . q{::} . $field } = sub { my ($self) = @_; return $self->{$field} };
}
for my $name ( values %KIND_NAME, 'LibraryNotFound' ) {
    @{ __PACKAGE__ . "::${name}::ISA" } = (__PACKAGE__);
}
use strict 'refs';

1;

__END__

=head1 NAME

Math::RiceMath::Rounding::Error - error classes of Math::RiceMath::Rounding

=head1 SYNOPSIS

    eval { Math::RiceMath::Rounding::round_decimals( 1, 2, 99, 0 ); 1 } or do {
        my $err = $@;
        print $err->kind_name, ' ', $err->field, "\n";
    };

=head1 DESCRIPTION

Each C status kind has one subclass: InvalidInput, Length, Overflow,
NullPointer and Internal.
The class LibraryNotFound reports a missing C library.
An error object stringifies to its message.

=head1 METHODS

=over

=item throw(%fields)

Dies with a new object of the class.

=item status, kind, kind_name, field, reason, position

The fields of the C detail. C<status> is the C status code.
C<field> is the argument name that the detail reports.
C<position> is undef when the C library gives no position.

=item message

The text that the object gives as a string.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
