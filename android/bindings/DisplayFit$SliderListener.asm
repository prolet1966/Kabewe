classWriter.visit(V11, ACC_SUPER, "app/kabewe/engine/DisplayFit$SliderListener", null, "java/lang/Object", new String[] { "android/widget/SeekBar$OnSeekBarChangeListener" });
classWriter.visitNestHost("app/kabewe/engine/DisplayFit");
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$SliderListener", "app/kabewe/engine/DisplayFit", "SliderListener", ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/DisplayFit$Change", "app/kabewe/engine/DisplayFit", "Change", ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("android/widget/SeekBar$OnSeekBarChangeListener", "android/widget/SeekBar", "OnSeekBarChangeListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
{
fieldVisitor = classWriter.visitField(0, "change", "Lapp/kabewe/engine/DisplayFit$Change;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "label", "Landroid/widget/TextView;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "min", "I", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(0, "name", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Landroid/widget/TextView;Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ALOAD, 2);
methodVisitor.visitVarInsn(ILOAD, 3);
methodVisitor.visitVarInsn(ALOAD, 4);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/DisplayFit$SliderListener", "rustInit", "(Landroid/widget/TextView;Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onProgressChanged", "(Landroid/widget/SeekBar;IZ)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onStartTrackingTouch", "(Landroid/widget/SeekBar;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "onStopTrackingTouch", "(Landroid/widget/SeekBar;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Landroid/widget/TextView;Ljava/lang/String;ILapp/kabewe/engine/DisplayFit$Change;)V", null, null);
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
