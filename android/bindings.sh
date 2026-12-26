#!/usr/bin/env bash
# Build Android component entry points, fields and callback adapters only.
set -euo pipefail
out=$(realpath "$1")
mkdir -p "$out/app/kabewe/engine"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
{
cat <<'JAVA'
import java.nio.file.*;
import jdk.internal.org.objectweb.asm.*;
class Bindings implements Opcodes {
JAVA
i=0
for f in bindings/*.asm; do
 echo "static void emit$i(Path path)throws Exception {"
 echo 'ClassWriter classWriter=new ClassWriter(ClassWriter.COMPUTE_FRAMES); MethodVisitor methodVisitor; FieldVisitor fieldVisitor;'
 cat "$f"
 echo "classWriter.visitEnd();Files.write(path.resolve(\"$(basename "$f" .asm).class\"),classWriter.toByteArray());}"
 i=$((i+1))
done
echo 'public static void main(String[] a)throws Exception {Path p=Path.of(a[0]);'
for ((j=0;j<i;j++)); do echo "emit$j(p);"; done
echo '}}'
} > "$tmp/Bindings.java"
opt=--add-exports=java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED
javac "$opt" "$tmp/Bindings.java"
java "$opt" -cp "$tmp" Bindings "$out/app/kabewe/engine"
