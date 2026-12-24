# Security and supported use

This experimental compiler accepts trusted local input only. The generated
programs are native executables with the permissions of the caller. Memory
access is unchecked. The self-host has fixed buffers and can overwrite the
specified output file. Use disposable output paths and a separate environment
when developing the compiler. Do not expose it as a compilation service.

For security reports use GitHub private vulnerability reporting if enabled
on the publishing repository. Otherwise contact the maintainers privately
before sharing sensitive details. Include the revision and platform.
