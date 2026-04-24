@echo off
set DEXCEL=%~dp0target\release\dexcel.exe
echo ====================================
echo dexcel 工具使用示例
echo ====================================
echo.

echo 1. 创建测试 Excel 文件
echo -------------------
%DEXCEL% write -f example.xlsx -x 1 -y 1 -v "姓名"
%DEXCEL% write -f example.xlsx -x 1 -y 2 -v "年龄"
%DEXCEL% write -f example.xlsx -x 1 -y 3 -v "城市"
%DEXCEL% write -f example.xlsx -x 2 -y 1 -v "张三"
%DEXCEL% write -f example.xlsx -x 2 -y 2 -v "25"
%DEXCEL% write -f example.xlsx -x 2 -y 3 -v "北京"
%DEXCEL% write -f example.xlsx -x 3 -y 1 -v "李四"
%DEXCEL% write -f example.xlsx -x 3 -y 2 -v "30"
%DEXCEL% write -f example.xlsx -x 3 -y 3 -v "上海"
echo.

echo 2. 读取整个文件
echo -------------------
%DEXCEL% read -f example.xlsx
echo.

echo 3. 读取第2行开始的数据（2行）
echo -------------------
%DEXCEL% read -f example.xlsx -r 2 -n 2
echo.

echo 4. 只读取姓名列（第1列）
echo -------------------
%DEXCEL% read -f example.xlsx -c 1 -m 1
echo.

echo 5. 读取最后一列（城市列）
echo -------------------
%DEXCEL% read -f example.xlsx -c -1 -m 1
echo.

echo 6. 读取特定单元格（第2行，第2列）
echo -------------------
%DEXCEL% read -f example.xlsx -r 2 -n 1 -c 2 -m 1
echo.

echo ====================================
echo 示例完成！
echo ====================================
