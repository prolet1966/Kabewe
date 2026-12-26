classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$5", null, "java/lang/Object", new String[] { "java/lang/Runnable" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit", "edit", "(Lapp/kabewe/engine/Home;I)V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$5", null, null, 0);
classWriter.visitInnerClass("android/content/SharedPreferences$Editor", "android/content/SharedPreferences", "Editor", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$tab", "[I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$p", "Landroid/content/SharedPreferences;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$slot", "I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$home", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$sheetRef", "[Lapp/kabewe/engine/Sheet;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "([ILandroid/content/SharedPreferences;ILapp/kabewe/engine/Home;[Lapp/kabewe/engine/Sheet;)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$5", "val$tab", "[I");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$5", "val$p", "Landroid/content/SharedPreferences;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ILOAD, 3);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$5", "val$slot", "I");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$5", "val$home", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 5);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$5", "val$sheetRef", "[Lapp/kabewe/engine/Sheet;");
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
