classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$Preview", null, "android/widget/ImageView", null);
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Preview", "app/kabewe/engine/DisplayFit", "Preview", ACC_STATIC);
{
fieldVisitor = classWriter.visitField(0, "fit", "Lapp/kabewe/engine/DisplayFit;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "landscape", "Z", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Home;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/widget/ImageView", "<init>", "(Landroid/content/Context;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PROTECTED | ACC_NATIVE, "onDraw", "(Landroid/graphics/Canvas;)V", null, null);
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
