package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Find;
use Test2::V0;

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "cannot close $path: $!";
    chomp @lines;
    return @lines;
}

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $path = $_;
            $path =~ s{\Aperl/}{}xms;
            $on_disk{$path} = 1;
        },
    },
    'perl'
);
delete $on_disk{MANIFEST};

my %listed = map { ( $_ => 1 ) } grep {m{\S}xms} read_lines('perl/MANIFEST');

for my $file ( sort keys %on_disk ) { ok( $listed{$file},  "in MANIFEST: $file" ) }
for my $file ( sort keys %listed )  { ok( -e "perl/$file", "exists: $file" ) }

my ($cargo) = map { m{\Aversion \s* = \s* "([^"]+)"}xms ? $1 : () } read_lines('Cargo.toml');

require Math::RiceMath::Rounding;
is( $Math::RiceMath::Rounding::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Rounding->can('VERSION'), 'module loads' );

done_testing;

1;
