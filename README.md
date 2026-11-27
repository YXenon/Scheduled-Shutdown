# Scheduled Shutdown

Are you using your pc overtime and can't stop yourself? Now you can. With this tool you can shutdown your pc instantly after a specified time. You won't be able to turn it back on up until a time set by you.

## Installation

Currently, this only works on Linux-based systems, for Windows and Mac please wait for future updates.

1. Go to Releases, and download the latest `daemon.zip` file.
2. Unzip and modify `config/config.toml` file according to your needs.

    ```toml
    [schedule]
    start = "07:00"
    shutdown = "23:00"
    ```

    The time between `start` and `shutdown` is the time in which the you will be able to use your pc. It will automatically shutdown at `shutdown` time.

3. Run `register.sh` file and the daemon will be registered automatically. It will require sudo access.

## Contributions

🤝 All contributions are welcomed. Please create a pull request with your changes and I will try to review it asap.

> **Was AI used in this project ?**
Only for help when coding, not for generating the project.
