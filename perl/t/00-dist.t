use strict;
use warnings;
use Test2::V0;
use File::Find;

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub { -f $_ and ( my $p = $_ ) =~ s{\Aperl/}{} and $on_disk{$p} = 1 },
    },
    'perl'
);
delete $on_disk{MANIFEST};

open my $fh, '<', 'perl/MANIFEST' or die "no MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep { /\S/ } <$fh>;
close $fh;

for my $f ( sort keys %on_disk ) { ok( $listed{$f} || $f eq 'MANIFEST', "in MANIFEST: $f" ) }
for my $f ( sort keys %listed ) { ok( -e "perl/$f", "exists: $f" ) }

open my $cf, '<', 'Cargo.toml' or die "no Cargo.toml: $!";
my ($cargo) = map { /\Aversion\s*=\s*"([^"]+)"/ ? $1 : () } <$cf>;
close $cf;

require Math::RiceMath::Rounding;
is( $Math::RiceMath::Rounding::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Rounding->can('VERSION'), 'module loads' );

done_testing;
