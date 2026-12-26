classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Icons", null, "android/graphics/drawable/Drawable", null);
classWriter.visitNestMember("app/kabewe/engine/Icons$Glyph");
classWriter.visitInnerClass("android/graphics/Paint$Cap", "android/graphics/Paint", "Cap", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/graphics/Paint$Join", "android/graphics/Paint", "Join", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/graphics/Paint$Style", "android/graphics/Paint", "Style", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("app/kabewe/engine/Icons$Glyph", "app/kabewe/engine/Icons", "Glyph", ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/graphics/Path$Direction", "android/graphics/Path", "Direction", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "paint", "Landroid/graphics/Paint;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "path", "Landroid/graphics/Path;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Icons$Glyph;I)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/graphics/drawable/Drawable", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ILOAD, 2);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Icons", "rustInit", "(Lapp/kabewe/engine/Icons$Glyph;I)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_VARARGS | ACC_NATIVE, "line", "([F)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "circle", "(FFF)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "star", "(FFF)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "draw", "(Landroid/graphics/Canvas;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "setAlpha", "(I)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "setColorFilter", "(Landroid/graphics/ColorFilter;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "getOpacity", "()I", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Lapp/kabewe/engine/Icons$Glyph;I)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC, "<clinit>", "()V", null, null);
methodVisitor.visitLdcInsn("kabewe");
methodVisitor.visitMethodInsn(INVOKESTATIC, "java/lang/System", "loadLibrary", "(Ljava/lang/String;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
