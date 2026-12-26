classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/Walls$Player$PowerModeReceiver", null, "android/content/BroadcastReceiver", null);
classWriter.visitNestHost("app/kabewe/engine/Walls");
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player", "app/kabewe/engine/Walls", "Player", ACC_FINAL);
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player$PowerModeReceiver", "app/kabewe/engine/Walls$Player", "PowerModeReceiver", 0);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$1", "Lapp/kabewe/engine/Walls$Player;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Walls$Player;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/Walls$Player$PowerModeReceiver", "this$1", "Lapp/kabewe/engine/Walls$Player;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/content/BroadcastReceiver", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onReceive", "(Landroid/content/Context;Landroid/content/Intent;)V", null, null);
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
