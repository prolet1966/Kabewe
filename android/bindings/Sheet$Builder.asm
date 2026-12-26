classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Sheet$Builder", null, "java/lang/Object", null);
classWriter.visitNestHost("app/kabewe/engine/Sheet");
classWriter.visitInnerClass("app/kabewe/engine/Sheet$Builder", "app/kabewe/engine/Sheet", "Builder", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/content/DialogInterface$OnClickListener", "android/content/DialogInterface", "OnClickListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("app/kabewe/engine/Sheet$SheetLayout", "app/kabewe/engine/Sheet", "SheetLayout", 0);
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "a", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "body", "Landroid/view/View;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "negative", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "no", "Landroid/content/DialogInterface$OnClickListener;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "yes", "Landroid/content/DialogInterface$OnClickListener;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "title", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "tag", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "message", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "positive", "Ljava/lang/String;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Home;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Sheet$Builder", "rustInit", "(Lapp/kabewe/engine/Home;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "tag", "(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "setTitle", "(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "setView", "(Landroid/view/View;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "setMessage", "(Ljava/lang/String;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "setNegativeButton", "(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "setPositiveButton", "(Ljava/lang/String;Landroid/content/DialogInterface$OnClickListener;)Lapp/kabewe/engine/Sheet$Builder;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "create", "()Lapp/kabewe/engine/Sheet;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "show", "()V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Lapp/kabewe/engine/Home;)V", null, null);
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
