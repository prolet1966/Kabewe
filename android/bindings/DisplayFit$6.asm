classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$6", null, "java/lang/Object", new String[] { "java/lang/Runnable" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit", "edit", "(Lapp/kabewe/engine/Home;I)V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$6", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Target", "app/kabewe/engine/DisplayFit", "Target", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/Sheet$Builder", "app/kabewe/engine/Sheet", "Builder", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/content/DialogInterface$OnClickListener", "android/content/DialogInterface", "OnClickListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$6$1", null, null, 0);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$home", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$target", "Lapp/kabewe/engine/DisplayFit$Target;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$tab", "[I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$p", "Landroid/content/SharedPreferences;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$fits", "[Lapp/kabewe/engine/DisplayFit;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$sheetRef", "[Lapp/kabewe/engine/Sheet;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Home;Lapp/kabewe/engine/DisplayFit$Target;[ILandroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[Lapp/kabewe/engine/Sheet;)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$home", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$target", "Lapp/kabewe/engine/DisplayFit$Target;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 3);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$tab", "[I");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$p", "Landroid/content/SharedPreferences;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 5);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$fits", "[Lapp/kabewe/engine/DisplayFit;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 6);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$6", "val$sheetRef", "[Lapp/kabewe/engine/Sheet;");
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
