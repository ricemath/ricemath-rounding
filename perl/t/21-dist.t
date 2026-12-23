package main;

use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Copy     qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Test2::V0;

my $source = File::Spec->catdir( $Bin, File::Spec->updir );

if ( system('make --version >/dev/null 2>&1') != 0 ) {
    skip_all('make is not installed');
}

# Copy perl/ to a temporary directory outside the tree.
my $temp = tempdir( 'ricemath-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
my $copy = File::Spec->catdir( $temp, 'perl' );
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $relative = File::Spec->abs2rel( $_, $source );
            my $target   = File::Spec->catfile( $copy, $relative );
            make_path( dirname($target) );
            copy( $_, $target ) or croak "cannot copy $_: $!";
        },
    },
    $source
);

# The dist version comes from the copy, so no file of the tree changes.
sub run_in_copy {
    my (@command) = @_;
    my $log       = File::Spec->catfile( $temp, 'run.log' );
    my $cmd       = join q{ }, map {"'$_'"} @command;
    my $status    = system("cd '$copy' && $cmd >'$log' 2>&1");
    if ( $status != 0 && open my $fh, '<', $log ) {
        diag $_ for <$fh>;
        close $fh or croak "cannot close $log: $!";
    }
    return $status == 0;
}

ok( run_in_copy( $^X,    'Makefile.PL' ), 'perl Makefile.PL works' );
ok( run_in_copy( 'make', 'distcheck' ),   'make distcheck works' );
ok( run_in_copy( 'make', 'dist' ),        'make dist works' );

my @tarball = glob File::Spec->catfile( $copy, '*.tar.gz' );
is( scalar @tarball, 1, 'make dist wrote one tarball in the copy' );

done_testing;

1;
