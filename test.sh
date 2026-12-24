#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

./build.sh

TEST_CLASSES="build/test-classes"
FIXTURE="build/nekuloader-player-test.wav"
FAKE_ADB="$PWD/src/test/resources/fake-adb.sh"

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    SEP=";"
    # Windows cannot start a shell script directly.
    printf '@"%s" "%s" %%*\r\n' "$(cygpath -w "$BASH")" "$(cygpath -m "$FAKE_ADB")" > build/fake-adb.cmd
    FAKE_ADB="$(cygpath -w "$PWD/build/fake-adb.cmd")"
    ;;
  *) SEP=":" ;;
esac

rm -rf "$TEST_CLASSES"
mkdir -p "$TEST_CLASSES"

find src/test/java -type f -name '*.java' -print0 \
  | xargs -0 javac -encoding UTF-8 -cp "build/classes${SEP}lib/*" -d "$TEST_CLASSES"
find "$TEST_CLASSES" -name '._*' -type f -delete

ffmpeg -y -v error -f lavfi -i sine=frequency=440:duration=1 \
  -metadata title=NekuLoaderTest \
  -metadata artist=deviver \
  -metadata album=PlayerSmoke \
  "$FIXTURE"

java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.downloader.ProviderCapabilitiesTest
java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.utils.DownloadHistoryStoreTest
java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.utils.ToolLocatorTest
java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.player.PlayerSmokeTest "$FIXTURE"

export NEKULOADER_ADB="$FAKE_ADB"
export FAKE_ADB_LOG="$PWD/build/nekuloader-fake-adb.log"
rm -f "$FAKE_ADB_LOG"
java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.downloader.DeviceTransferManagerTest

if [ "${RUN_AUDIO_PLAYBACK_TEST:-0}" = "1" ]; then
  java -cp "$TEST_CLASSES${SEP}build/classes${SEP}lib/*" com.musicdownloader.player.PlayerSmokeTest "$FIXTURE" --playback
fi

find . -name '._*' -type f -delete

echo "All tests passed"
