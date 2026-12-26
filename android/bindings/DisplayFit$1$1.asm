classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$1$1", null, "java/lang/Object", new String[] { "java/lang/Runnable" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit$1", "run", "()V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$1", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$1$1", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Preview", "app/kabewe/engine/DisplayFit", "Preview", ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$k", "I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$0", "Lapp/kabewe/engine/DisplayFit$1;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/DisplayFit$1;I)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$1$1", "this$0", "Lapp/kabewe/engine/DisplayFit$1;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ILOAD, 2);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$1$1", "val$k", "I");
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
