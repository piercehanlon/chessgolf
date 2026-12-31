# Builds play.jar from the engine's sources, which lie in the current folder, and
# the host, which lies in host/.
set -e
# Java sizes its heap from the computer's memory, which does not fit under a
# limit on address space. These tools need little.
small='-J-Xms16m -J-Xmx256m -J-XX:+UseSerialGC'
javac $small -nowarn -d classes *.java host/*.java
java -Xms16m -Xmx256m -XX:+UseSerialGC -cp classes Stage classes
javac $small -nowarn -d classes -cp classes Staged.java
printf 'Main-Class: AppletHost\nAdd-Opens: java.desktop/java.awt\n' > manifest
jar $small --create --file play.jar --manifest manifest -C classes .
