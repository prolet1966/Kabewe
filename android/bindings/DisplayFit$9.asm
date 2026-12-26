classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$9", null, "java/lang/Object", new String[] { "java/lang/Runnable" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitOuterClass("app/kabewe/engine/DisplayFit", "showPresetPicker", "(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;)V");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$9", null, null, 0);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Preview", "app/kabewe/engine/DisplayFit", "Preview", ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$home", "Lapp/kabewe/engine/Home;", null, null);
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
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$tab", "[I", null, null);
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
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$refreshEditor", "Ljava/lang/Runnable;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "val$picker", "[Lapp/kabewe/engine/Sheet;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Home;Landroid/content/SharedPreferences;[Lapp/kabewe/engine/DisplayFit;[I[ZLapp/kabewe/engine/DisplayFit$Preview;Ljava/lang/Runnable;[Lapp/kabewe/engine/Sheet;)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$home", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$p", "Landroid/content/SharedPreferences;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 3);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$fits", "[Lapp/kabewe/engine/DisplayFit;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$tab", "[I");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 5);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$dirty", "[Z");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 6);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$preview", "Lapp/kabewe/engine/DisplayFit$Preview;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 7);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$refreshEditor", "Ljava/lang/Runnable;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 8);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/DisplayFit$9", "val$picker", "[Lapp/kabewe/engine/Sheet;");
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
