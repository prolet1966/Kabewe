classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/Home$IntervalAdapter", "Landroid/widget/ArrayAdapter<Ljava/lang/String;>;", "android/widget/ArrayAdapter", null);
classWriter.visitNestHost("app/kabewe/engine/Home");
classWriter.visitInnerClass("app/kabewe/engine/Home$IntervalAdapter", "app/kabewe/engine/Home", "IntervalAdapter", 0);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$0", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Home;Landroid/content/Context;I[Ljava/lang/String;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/Home$IntervalAdapter", "this$0", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitVarInsn(ILOAD, 3);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/widget/ArrayAdapter", "<init>", "(Landroid/content/Context;I[Ljava/lang/Object;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "getView", "(ILandroid/view/View;Landroid/view/ViewGroup;)Landroid/view/View;", null, null);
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
