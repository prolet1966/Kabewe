classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$2", null, "java/lang/Object", new String[] { "java/lang/Runnable" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit", "edit", "(Lapp/kabewe/engine/Home;I)V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Preview", "app/kabewe/engine/DisplayFit", "Preview", ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2$1", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Change", "app/kabewe/engine/DisplayFit", "Change", ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2$2", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2$3", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2$4", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$2$5", null, null, 0);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$editor", "Landroid/widget/LinearLayout;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$tab", "[I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$fits", "[Lapp/kabewe/engine/DisplayFit;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$home", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$dirty", "[Z", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$preview", "Lapp/kabewe/engine/DisplayFit$Preview;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Landroid/widget/LinearLayout;[I[Lapp/kabewe/engine/DisplayFit;Lapp/kabewe/engine/Home;[ZLapp/kabewe/engine/DisplayFit$Preview;)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$editor", "Landroid/widget/LinearLayout;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$tab", "[I");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 3);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$fits", "[Lapp/kabewe/engine/DisplayFit;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$home", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 5);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$dirty", "[Z");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 6);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$2", "val$preview", "Lapp/kabewe/engine/DisplayFit$Preview;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "run", "()V", null, null);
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
