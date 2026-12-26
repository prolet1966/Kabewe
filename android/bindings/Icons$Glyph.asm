classWriter.visit(V11, ACC_FINAL | ACC_SUPER | ACC_ENUM, "app/kabewe/engine/Icons$Glyph", "Ljava/lang/Enum<Lapp/kabewe/engine/Icons$Glyph;>;", "java/lang/Enum", null);
classWriter.visitNestHost("app/kabewe/engine/Icons");
classWriter.visitInnerClass("app/kabewe/engine/Icons$Glyph", "app/kabewe/engine/Icons", "Glyph", ACC_FINAL | ACC_STATIC | ACC_ENUM);
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "brandStar", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "gallery", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "batches", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "settings", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "shield", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "search", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "close", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "check", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "multiSelect", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "folderLock", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "refresh", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "history", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "activity", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "palette", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "externalLink", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "eye", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "chevronDown", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, "chevronUp", "Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
fieldVisitor = classWriter.visitField(ACC_PRIVATE | ACC_STATIC | ACC_SYNTHETIC, "$VALUES", "[Lapp/kabewe/engine/Icons$Glyph;", null, null);
fieldVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "values", "()[Lapp/kabewe/engine/Icons$Glyph;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PUBLIC | ACC_STATIC | ACC_NATIVE, "valueOf", "(Ljava/lang/String;)Lapp/kabewe/engine/Icons$Glyph;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE, "<init>", "(Ljava/lang/String;I)V", "()V", null);
methodVisitor.visitVarInsn(ALOAD, 0);
methodVisitor.visitVarInsn(ALOAD, 1);
methodVisitor.visitVarInsn(ILOAD, 2);
methodVisitor.visitMethodInsn(INVOKESPECIAL, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE | ACC_SYNTHETIC, "$values", "()[Lapp/kabewe/engine/Icons$Glyph;", null, null);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_STATIC, "<clinit>", "()V", null, null);
methodVisitor.visitLdcInsn("kabewe");
methodVisitor.visitMethodInsn(INVOKESTATIC, "java/lang/System", "loadLibrary", "(Ljava/lang/String;)V", false);
methodVisitor.visitMethodInsn(INVOKESTATIC, "app/kabewe/engine/Icons$Glyph", "rustStatic", "()V", false);
methodVisitor.visitInsn(RETURN);
methodVisitor.visitMaxs(0, 0);
methodVisitor.visitEnd();
}
{
methodVisitor = classWriter.visitMethod(ACC_PRIVATE | ACC_STATIC | ACC_NATIVE, "rustStatic", "()V", null, null);
methodVisitor.visitEnd();
}
