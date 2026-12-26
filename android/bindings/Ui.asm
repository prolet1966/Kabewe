classWriter.visit(V11, ACC_FINAL | ACC_SUPER, "app/kabewe/engine/Ui", null, "java/lang/Object", null);
classWriter.visitNestMember("app/kabewe/engine/Ui$SkewGradientDrawable");
classWriter.visitNestMember("app/kabewe/engine/Ui$DotGridDrawable");
classWriter.visitNestMember("app/kabewe/engine/Ui$Painted");
classWriter.visitInnerClass("app/kabewe/engine/Ui$DotGridDrawable", "app/kabewe/engine/Ui", "DotGridDrawable", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/Ui$SkewGradientDrawable", "app/kabewe/engine/Ui", "SkewGradientDrawable", ACC_FINAL | ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/Icons$Glyph", "app/kabewe/engine/Icons", "Glyph", ACC_FINAL | ACC_STATIC | ACC_ENUM);
classWriter.visitInnerClass("android/view/View$OnLayoutChangeListener", "android/view/View", "OnLayoutChangeListener", ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT | ACC_INTERFACE);
classWriter.visitInnerClass("android/widget/LinearLayout$LayoutParams", "android/widget/LinearLayout", "LayoutParams", ACC_PUBLIC | ACC_STATIC);
classWriter.visitInnerClass("android/view/ViewGroup$LayoutParams", "android/view/ViewGroup", "LayoutParams", ACC_PUBLIC | ACC_STATIC);
classWriter.visitInnerClass("app/kabewe/engine/Ui$Painted", "app/kabewe/engine/Ui", "Painted", ACC_PRIVATE | ACC_STATIC | ACC_ABSTRACT);
classWriter.visitInnerClass("java/lang/invoke/MethodHandles$Lookup", "java/lang/invoke/MethodHandles", "Lookup", ACC_PUBLIC | ACC_FINAL | ACC_STATIC);
{
methodVisitor = classWriter.visitMethod(0, "<init>", "()V", null, null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Object", "<init>", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "dp", "(Landroid/content/Context;I)I", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "dotGrid", "(Landroid/content/Context;Lapp/kabewe/engine/Theme;)Landroid/graphics/drawable/Drawable;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "round", "(IIII)Landroid/graphics/drawable/GradientDrawable;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "ripple", "(Lapp/kabewe/engine/Theme;Landroid/graphics/drawable/Drawable;)Landroid/graphics/drawable/Drawable;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "surface", "(Lapp/kabewe/engine/Home;Z)Landroid/graphics/drawable/Drawable;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "action", "(Lapp/kabewe/engine/Home;ZI)Landroid/graphics/drawable/Drawable;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "text", "(Landroid/content/Context;Ljava/lang/String;FIZ)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "mono", "(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "icon", "(Landroid/widget/TextView;Lapp/kabewe/engine/Icons$Glyph;IIZ)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "iconAction0", "(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "kicker", "(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "heading", "(Lapp/kabewe/engine/Home;Ljava/lang/String;Ljava/lang/String;)Landroid/widget/LinearLayout;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "interactive", "(Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "control", "(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "primaryButton", "(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "tonalButton", "(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "ghostButton", "(Lapp/kabewe/engine/Home;Ljava/lang/String;)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "button", "(Lapp/kabewe/engine/Home;Ljava/lang/String;Z)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "chip", "(Lapp/kabewe/engine/Home;Ljava/lang/String;Z)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "styleChip", "(Lapp/kabewe/engine/Home;Landroid/widget/TextView;Z)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "statusPill", "(Lapp/kabewe/engine/Home;Ljava/lang/String;II)Landroid/widget/TextView;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "column", "(Landroid/content/Context;)Landroid/widget/LinearLayout;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "card", "(Lapp/kabewe/engine/Home;)Landroid/widget/LinearLayout;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "row", "(Landroid/content/Context;)Landroid/widget/LinearLayout;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "weight", "()Landroid/widget/LinearLayout$LayoutParams;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "gap", "(Landroid/content/Context;I)Landroid/widget/LinearLayout$LayoutParams;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC | ACC_NATIVE, "addAction", "(Landroid/widget/LinearLayout;Landroid/view/View;)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "lambda$icon$0", "(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC, "bind0", "(ILandroid/widget/TextView;)Landroid/view/View$OnLayoutChangeListener;", null, null);
methodVisitor.visitVarInsn(ILOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitInvokeDynamicInsn("onLayoutChange", "(ILandroid/widget/TextView;)Landroid/view/View$OnLayoutChangeListener;", new Handle(Opcodes.H_INVOKESTATIC, "java/lang/invoke/LambdaMetafactory", "metafactory", "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;", false), new Object[]{Type.getType("(Landroid/view/View;IIIIIIII)V"), new Handle(Opcodes.H_INVOKESTATIC, "app/kabewe/engine/Ui", "lambda$icon$0", "(ILandroid/widget/TextView;Landroid/view/View;IIIIIIII)V", false), Type.getType("(Landroid/view/View;IIIIIIII)V")});
methodVisitor.visitInsn(ARETURN);
methodVisitor.visitMaxs(0, 0);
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
