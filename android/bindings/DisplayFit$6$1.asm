classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$6$1", null, "java/lang/Object", new String[] { "android/content/DialogInterface$OnClickListener" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit$6", "run", "()V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$6", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$6$1", null, null, 0);
classWriter.visitInnerClass("android/content/SharedPreferences$Editor", "android/content/SharedPreferences", "Editor", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Target", "app/kabewe/engine/DisplayFit", "Target", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/content/DialogInterface$OnClickListener", "android/content/DialogInterface", "OnClickListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$0", "Lapp/kabewe/engine/DisplayFit$6;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/DisplayFit$6;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6$1", "this$0", "Lapp/kabewe/engine/DisplayFit$6;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onClick", "(Landroid/content/DialogInterface;I)V", null, null);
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
