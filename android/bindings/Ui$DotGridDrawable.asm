classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Ui$DotGridDrawable", null, "app/kabewe/engine/Ui$Painted", null);
classWriter.visitNestHost("app/kabewe/engine/Ui");
classWriter.visitInnerClass("app/kabewe/engine/Ui$Painted", "app/kabewe/engine/Ui", "Painted", ACC_PRIVATE | ACC_STATIC | ACC_ABSTRACT);
classWriter.visitInnerClass("app/kabewe/engine/Ui$DotGridDrawable", "app/kabewe/engine/Ui", "DotGridDrawable", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/graphics/Shader$TileMode", "android/graphics/Shader", "TileMode", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/graphics/Paint$Cap", "android/graphics/Paint", "Cap", ACC_PUBLIC | ACC_FINAL | ACC_STATIC | ACC_ENUM);
{
fieldVisitor = classWriter.visitField(0, "density", "F", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "dots", "[F", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "lower", "Landroid/graphics/Shader;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "t", "Lapp/kabewe/engine/Theme;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "upper", "Landroid/graphics/Shader;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Theme;F)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Ui$Painted", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(FLOAD, 2);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Ui$DotGridDrawable", "rustInit", "(Lapp/kabewe/engine/Theme;F)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PROTECTED | ACC_NATIVE, "onBoundsChange", "(Landroid/graphics/Rect;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "draw", "(Landroid/graphics/Canvas;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Lapp/kabewe/engine/Theme;F)V", null, null);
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
