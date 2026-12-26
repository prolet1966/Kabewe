classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/Walls$Player$WallpaperGestures", null, "android/view/GestureDetector$SimpleOnGestureListener", null);
classWriter.visitNestHost("app/kabewe/engine/Walls");
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player", "app/kabewe/engine/Walls", "Player", ACC_FINAL);
classWriter.visitInnerClass("app/kabewe/engine/Walls$Player$WallpaperGestures", "app/kabewe/engine/Walls$Player", "WallpaperGestures", 0);
classWriter.visitInnerClass("android/view/GestureDetector$SimpleOnGestureListener", "android/view/GestureDetector", "SimpleOnGestureListener", ACC_PUBLIC | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_FINAL | ACC_SYNTHETIC, "this$1", "Lapp/kabewe/engine/Walls$Player;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Walls$Player;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(PUTFIELD, "app/kabewe/engine/Walls$Player$WallpaperGestures", "this$1", "Lapp/kabewe/engine/Walls$Player;");
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/view/GestureDetector$SimpleOnGestureListener", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onDown", "(Landroid/view/MotionEvent;)Z", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onDoubleTap", "(Landroid/view/MotionEvent;)Z", null, null);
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
