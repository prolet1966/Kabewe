classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Sheet", null, "android/app/Dialog", null);
classWriter.visitNestMember("app/kabewe/engine/Sheet$Builder");
classWriter.visitNestMember("app/kabewe/engine/Sheet$SheetLayout");
classWriter.visitInnerClass("app/kabewe/engine/Sheet$Builder", "app/kabewe/engine/Sheet", "Builder", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("android/R$style", "android/R", "style", ACC_PUBLIC | ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/Sheet$SheetLayout", "app/kabewe/engine/Sheet", "SheetLayout", 0);
classWriter.visitInnerClass("app/kabewe/engine/Icons$Glyph", "app/kabewe/engine/Icons", "Glyph", ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/widget/LinearLayout$LayoutParams", "android/widget/LinearLayout", "LayoutParams", ACC_PUBLIC | ACC_STATIC);
classWriter.visitInnerClass("android/view/ViewGroup$LayoutParams", "android/view/ViewGroup", "LayoutParams", ACC_PUBLIC | ACC_STATIC);
classWriter.visitInnerClass("android/widget/FrameLayout$LayoutParams", "android/widget/FrameLayout", "LayoutParams", ACC_PUBLIC | ACC_STATIC);
classWriter.visitInnerClass("android/view/View$OnClickListener", "android/view/View", "OnClickListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("android/content/DialogInterface$OnClickListener", "android/content/DialogInterface", "OnClickListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("java/lang/invoke/MethodHandles$Lookup", "java/lang/invoke/MethodHandles", "Lookup", ACC_PUBLIC | ACC_FINAL | ACC_STATIC);
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "activity", "Lapp/kabewe/engine/Home;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "cancel", "Landroid/widget/TextView;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE, "primary", "Landroid/widget/TextView;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(0, "<init>", "(Lapp/kabewe/engine/Sheet$Builder;Lapp/kabewe/engine/Sheet$SheetLayout;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Sheet", "<init>", "(Lapp/kabewe/engine/Sheet$Builder;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE, "<init>", "(Lapp/kabewe/engine/Sheet$Builder;)V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(GETFIELD, "app/kabewe/engine/Sheet$Builder", "a", "Lapp/kabewe/engine/Home;");
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitFieldInsn(GETFIELD, "app/kabewe/engine/Sheet$Builder", "a", "Lapp/kabewe/engine/Home;");
methodVisitor.visitFieldInsn(GETFIELD, "app/kabewe/engine/Home", "skin", "Lapp/kabewe/engine/Theme;");
methodVisitor.visitFieldInsn(GETFIELD, "app/kabewe/engine/Theme", "isDark", "Z");
Label label0 = new Label();
methodVisitor.visitJumpInsn(IFEQ, label0);
methodVisitor.visitLdcInsn(Integer.valueOf(16974376));
Label label1 = new Label();
methodVisitor.visitJumpInsn(GOTO, label1);
methodVisitor.visitLabel(label0);
methodVisitor.visitLdcInsn(Integer.valueOf(16974396));
methodVisitor.visitLabel(label1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "android/app/Dialog", "<init>", "(Landroid/content/Context;I)V", false);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "app/kabewe/engine/Sheet", "rustInit", "(Lapp/kabewe/engine/Sheet$Builder;)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "newAction0", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "newAction1", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "finishAction", "(ILandroid/content/DialogInterface$OnClickListener;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "primary", "()Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_NATIVE, "committing", "()V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "show", "()V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PROTECTED | ACC_NATIVE, "onStop", "()V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "lambda$new$1", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_NATIVE, "lambda$new$0", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind0", "(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitInvokeDynamicInsn("onClick", "(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("(Landroid/view/View;)V"), new Handle(Opcodes.H_INVOKEVIRTUAL, "app/kabewe/engine/Sheet", "lambda$new$0", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", false), Type.getType("(Landroid/view/View;)V")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind1", "(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitInvokeDynamicInsn("onClick", "(Lapp/kabewe/engine/Sheet;Lapp/kabewe/engine/Sheet$Builder;)Landroid/view/View$OnClickListener;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("(Landroid/view/View;)V"), new Handle(Opcodes.H_INVOKEVIRTUAL, "app/kabewe/engine/Sheet", "lambda$new$1", "(Lapp/kabewe/engine/Sheet$Builder;Landroid/view/View;)V", false), Type.getType("(Landroid/view/View;)V")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_NATIVE, "rustInit", "(Lapp/kabewe/engine/Sheet$Builder;)V", null, null);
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
