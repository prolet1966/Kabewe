classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/DisplayFit$Target", null, "java/lang/Object", null);
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Target", "app/kabewe/engine/DisplayFit", "Target", ACC_FINAL | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(0, "bits", "Ljava/util/BitSet;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "label", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Ljava/util/BitSet;Ljava/lang/String;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/DisplayFit$Target", "rustInit", "(Ljava/util/BitSet;Ljava/lang/String;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Ljava/util/BitSet;Ljava/lang/String;)V", null, null);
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
