Plan: replace NuGet csproj props (NativeDir, authors), add csharp/pack.sh, call it from gate.sh, write nuget.yml per task, update README. Existing check_nupkg/package-test stay unless obsolete.
Done: nuget.yml, pack.sh, csproj NativeDir, gate calls pack.sh; pack.sh passes. Running shared_workflows tests.
