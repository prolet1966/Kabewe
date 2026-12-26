classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/Sheet$SheetLayout", null, "android/widget/LinearLayout", null);
classWriter.visitNestHost("app/kabewe/engine/Sheet");
classWriter.visitInnerClass("app/kabewe/engine/Sheet$SheetLayout", "app/kabewe/engine/Sheet", "SheetLayout", 0);
classWriter.visitInnerClass("android/view/View$MeasureSpec", "android/view/View", "MeasureSpec", ACC_PUBLIC | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(0, "a", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$0", "Lapp/kabewe/engine/Sheet;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Sheet;Landroid/content/Context;Lapp/kabewe/engine/Home;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/Sheet$SheetLayout", "this$0", "Lapp/kabewe/engine/Sheet;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/widget/LinearLayout", "<init>", "(Landroid/content/Context;)V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitVarInsn(ALOAD, 3);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Sheet$SheetLayout", "rustInit", "(Lapp/kabewe/engine/Sheet;Landroid/content/Context;Lapp/kabewe/engine/Home;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PROTECTED | ACC_NATIVE, "onMeasure", "(II)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Lapp/kabewe/engine/Sheet;Landroid/content/Context;Lapp/kabewe/engine/Home;)V", null, null);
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
