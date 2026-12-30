<!-- kilavuz: surum=0.4.0 html_sha256=653e9a651119b98f42364b64c0da5e57a50630ef9160bb5be22d67436c05f6a7 yer_tutucu -->
This guide is for Equiset v0.4.0 (`equiset-v0.4.0.html`).

# Equiset user guide

This guide walks you through Equiset step by step. Each step comes with a picture of the screen. The blue numbers in the pictures (① ② ③ …) are referred to by the same number in the text. Names of buttons and headings on the screen are shown in a frame (for example [[Continue]]); messages that appear on the screen are shown *in italics in quotation marks*.

The details of the method (how it is calculated and why it works this way) are not in this guide. For those, see the method guide: [docs/guide.md](guide.md). If you are reading this PDF on its own, the method guide is in Equiset's source repository, in the file `docs/guide.md`. You do not need to read the method guide to follow this guide.

## Quick start

If you are using Equiset for the first time, follow these five steps. Each step is explained in detail in its own section.

1. **File:** Drop the Excel file with your participant list onto the area with the dashed border, or click the area and choose the file. Compare the number of people with your own list, then press [[Continue]] (see Section 3).
2. **Variables:** On the [[Which variables should be balanced?]] screen, leave the switch on for the variables you want to be similar in the two groups and turn the others off. Check the type of each variable; if it is wrong, correct it with [[change type]] (see Section 4).
3. **Groups:** Enter the names of the groups and the number of people in each. To split the people equally between the two groups, you can press [[Split equally]] (see Section 5).
4. **Create groups:** When you are sure of your settings, press [[Create groups]]. Create the groups once for each study (see 6.3<!-- çapa: this-study -->).
5. **Result:** On the Result screen, read how similar the groups are and download the result file with [[Download Excel]]. If you close the page, the result is lost (see 6.2<!-- çapa: download-result -->).

## 1. What does Equiset do?

Equiset splits a list of participants into two groups (for example a treatment group and a control group) at random. While doing so, it makes the two groups similar on the variables you choose (such as age, gender or education). At the end it gives you an Excel file with the groups and with how similar the groups are.

Equiset is a single HTML file. You open the file in your browser; there is nothing to install and no internet connection is needed. Your participant list does not leave your computer: it is not sent anywhere, and every calculation is done on your own computer.

## 2. Before you start: your Excel file

Your participant list must be in an Excel file. There are three rules:

- **Headers in the first row:** the name of each column (for example Age, Gender).
- **One person per row:** each participant on a separate row.
- **One variable per column:** only one kind of information in a column.

It helps if one column identifies the participants: a student number or a code you have given (in the sample, the ID column, such as K001, K002). If there is no such column, participants are identified by their row number in Excel.

If you like, try the sample file first. The [[Download the sample file]] link on the File screen downloads the file `equiset-sample.xlsx`. The sample file has 55 people and five columns: ID, Age, Gender, Education, City. The people in the file are not real. A few cells in the Age and Education columns have been left empty on purpose (3 people have no age, 2 people have no education). Real lists have gaps like this too. How the program handles empty cells is decided by the [[People with missing information]] setting on the Groups step (see 5.1<!-- çapa: missing-people -->).

<!-- çapa: sample-assignment -->
> [!TIP]
> The pictures in this guide were taken with this file. The sample assignment was made with 20261216 entered as the [[Seed]]. The program itself generates a long (up to 20 digits) random seed every time it opens. So when you follow the same steps, the numbers on the Result screen will be different from those in the guide: for example, the heading may say "Small difference on 2 variables", and the means may be different. This is normal and does not mean that something went wrong. If you want to see exactly the result in the guide, open the [[Advanced]] section on the Groups step and enter 20261216 in the [[Seed]] field (see 5.1<!-- çapa: seed -->).

![The sample card on the File screen: a sample table with headers, the three rules and the Download the sample file link](user-guide/images/dosya-ornek-karti.png "Step 1: The sample card on the File screen")

① A sample table that shows what your file should look like. ② The three rules above. ③ [[Download the sample file]].

## 3. Step 1 · File

When you open Equiset, the first screen is the File screen, headed [[Choose your participant list]]. At the top of the screen there are five small dots and the step you are on ({{Step 1 of 5}}). Each dot is a step (File, Variables, Groups, Creating, Result); the dot of the step you are on is long and blue. Also at the top, on the right, there is a button with a gear (⚙) symbol; it stays in the same place on every screen of Equiset and opens the theme and language choices.

![File screen: the area for dropping the file, the sample card, the link for using previous settings and the Continue button](user-guide/images/dosya-ekrani.png "Step 1: File screen")

- ① Drag your file onto the area with the dashed border and drop it, or click the area and choose the file. Excel files (xlsx, xls, xlsb) and ods files can be read. The sentence {{The file does not leave your computer.}} below the area reminds you that the file is not sent anywhere.
- ② The [[Your file should look like this]] card is shown until a file is chosen.
- ③ [[Use settings from a previous study]]: for reusing settings you saved earlier (see 8.2).
- ④ Until you choose a file, the [[Continue]] button stays faded; the reason is written next to it: {{Choose a file first.}}

Once the file has been read, the screen looks like this:

![After the file is loaded: the file card, the Another file link, the link for changing the header row and the enabled Continue button](user-guide/images/dosya-yuklendi.png "Step 1: After the file is read")

① The file card: the name of the file, the number of people and columns ({{55 people · 5 variables}}), the sheet read and the header row. The program counts every column as a "variable"; the column that identifies the participants is included in this number.

Compare the number of people with your own list. If it does not match, the sheet or the header row may be wrong:

- If the file has more than one sheet, a [[change]] link appears next to the sheet name; choose the right sheet.
- <!-- çapa: header-row -->
  ② If the headers are not in the first row, use [[change]] on the [[Header row: 1 · change]] line to enter the number of the row that contains the headers.

③ With [[Another file]] you can choose a different file. ④ If everything is correct, press [[Continue]].

<!-- sayfa-sonu -->

### 3.1 Theme and language

When you press the gear button, a small panel opens. In the [[Theme]] row, choose [[Light]] or [[Dark]] to switch the screen to light or dark colors. This choice changes only the appearance; the pictures in this guide were taken with light colors. In the [[Language]] row with the globe symbol, choose the language of the program from the list; each language is written in its own name ({{Türkçe}}, {{English}}). Equiset opens in your browser's language (English if it is neither Turkish nor English) and remembers both choices. The language changes the texts on the screen and in the Excel file, not the assignment. To close the panel, press Esc or click outside the panel.

![Theme and language panel: the Theme row with the Light and Dark buttons, the Language row with the globe symbol and the language list](user-guide/images/tema-ve-dil-paneli.png "Theme and language panel")

## 4. Step 2 · Variables

The heading of this step is the question [[Which variables should be balanced?]] Here you choose which variables should be similar in the two groups. The sentence below the heading sums this up: {{Variables that are on are distributed so that the two groups are similar. Variables that are off are not used when forming the groups; if “Show in APA table” is ticked, they still appear in the table.}}

![Variables screen: the column identifying participants, a row for each variable, the switches on the right, the change type links and the boxes for proportional distribution](user-guide/images/bilgiler-liste.png "Step 2: Variables screen")

What is on the screen:

- ① [[Column identifying participants: ID · change]]: the program finds the column that identifies the participants by itself. This column is not balanced; it does not appear as a separate row in the list. If the wrong column was chosen, choose the right one with [[change]]. The list that opens with [[change]] also has a "None (Excel row number)" option; participants are then identified by their row number in Excel.
- Each column is a row: first the name of the column (Age), below it its type (Number, or how many categories it has, for example {{2 categories}}). In a column that is off and cannot be used (dates, the same value for everyone, or more than 20 different values), {{unusable}} is written instead of the type, and there is no [[change type]] link.
- ② The switch on the right of the row: chooses whether this variable is balanced. Its state is written next to it: {{balanced}} or {{not balanced}}.
- ③ [[change type]]: changes how the program reads this column.
- ④ [[Distribute each category proportionally between the groups]]: a box that appears only for variables with categories.
- [[On: 4 of 4]] and the switch next to it (at the top right of the list): turns all variables on or off at once. The text next to it shows how many variables are on: number on of the total. When all are on it says [[On: 4 of 4]], when all are off "On: 0 of 4", and when some are on, for example "On: 3 of 4". The column identifying participants and columns with the same value for everyone are not included in this number.

The three things people mix up most often on this step are the switch, [[change type]] and the proportional distribution box. Below we explain each of them with the columns of the sample file.

### 4.1 The switch: will this variable be balanced?

On the right of each variable's row there is a switch. The text next to the switch tells you the variable's state: {{balanced}} or {{not balanced}}. On a narrow screen (narrower than 900 pixels) this text is hidden; its meaning is given by the question in the heading and the line below it: [[Which variables should be balanced?]]

- **When the switch is on, it is blue** and the round knob is on the right. This variable is balanced: the program tries to make the two groups similar on this variable.
- **When the switch is off, it is gray** and the round knob is on the left. This variable is not balanced.

In the sample file, Age, Gender, Education and City come turned on. ID is not in the list; it is shown in the line above as the column identifying participants and is not balanced.

<!-- çapa: which-variables -->
Which variables should you turn on? Those measured before the study that you think could affect the outcome. For example, if you think age or education could affect the outcome, leave Age and Education on. Turn off a variable that has nothing to do with the outcome (for example the time the questionnaire was filled in). Turning on more variables than necessary makes balancing harder.

**What happens to a variable that is off?**

- It is not used when the groups are formed.
- It does not appear in the list of variables on the Result screen or in the balance chart; it is not on the Balance report sheet of the Excel file either. If the "Show in APA table" box on its row is ticked, it appears in the APA table and in the APA sheets of the Excel file; a footnote next to its name says that it was not used for balancing.
- If you chose not to include people with missing information in the groups (see 5.1<!-- çapa: missing-people -->), an empty cell in a variable that is off does not leave the person out. Only empty cells in variables that are on count.
- It stays as it is on the Assignment sheet of the Excel file. The column is not deleted and its values do not change.

### 4.2 change type: number or categories?

The second line below the heading sums up this link: {{“change type” decides whether a variable counts as a number or as categories: for a number the two groups’ means are compared, for categories the share of each category. Amounts such as scores and ages should be numbers; names such as school or province codes should be categories.}}

The program guesses the type of each column by itself. There are two types:

- **Number:** an amount; its size means something. In the sample file, Age. For a variable of type Number, the means of the two groups are brought closer together.
- **Categories:** a name or a class. In the sample file, Gender ({{2 categories}}), Education ({{4 categories}}), City ({{5 categories}}). For a variable with categories, the share of each category in the two groups is brought closer together.

If the guess is wrong, press the [[change type]] link. If the type is Number, it becomes categories; if it is categories, it becomes Number. When is this needed?

<!-- çapa: pretest-score -->
The scores of a short pretest from 0 to 8 have only a few different values, so the program may take this column for categories. A score is an amount; make its type Number. This way its mean is balanced between the groups.

![Pretest row: the type is shown as 9 categories, with the change type link next to it](user-guide/images/varyant-tur-once.png "Step 2: The Pretest column before its type is changed")

*A copy of the sample file, changed to show this situation.*

In this copy a Pretest column was added to the file (scores from 0 to 8). The program read it as [[9 categories]]. When you press the ① [[change type]] link, the type becomes [[Number]]:

![The same Pretest row after pressing the change type link: the type is now Number](user-guide/images/varyant-tur-sonra.png "Step 2: The Pretest column after its type is made Number")

*A copy of the sample file, changed to show this situation.*

When the type becomes Number, the proportional distribution box disappears; this box exists only for variables with categories.

It can also go the other way: the program takes a column with more than 10 different numbers, such as a school code, for a Number. These numbers are not an amount but names, so change its type to categories.

> [!WARNING]
> Do not change a real amount such as age, score or income to categories. The program would then count each different value as a separate category: in the sample file, if Age is changed to categories, 30 categories appear and the proportional distribution box shows up. This makes the balancing meaningless. If you pressed it by mistake, press the [[change type]] link once more; the type goes back to Number.

<!-- çapa: number-or-categories -->
> [!TIP]
> In short, ask yourself: "In this column, is 4 twice as much as 2?" If yes (score, age, income), the type should be Number. If no (school code, province code, group number), the type should be categories.

The program guesses Number for columns that contain only numbers and have more than 10 different values, and categories for those with fewer different values. If the list has fewer than 20 filled cells, the limit is half the number of filled cells. Numbers with a leading zero (e.g. 007) count as categories.

### 4.3 Distribute each category proportionally between the groups

This box appears only for variables that are on and have categories (in the sample, Gender, Education and City). If you tick the box, the people in each category of that variable are shared out between the two groups separately. The line below the box sums this up: {{If ticked, the people in each category of this variable are distributed between the two groups in proportion to the group sizes (equally if the groups are equal; if it does not divide exactly, there may be a difference of one person). If not ticked, the variable is still balanced, but small differences between the shares may remain.}}

![The Distribute each category proportionally between the groups box ticked on the Gender row](user-guide/images/bilgiler-esit-dagit.png "Step 2: The proportional distribution box ticked")

① In this picture the box is ticked for Gender. The sample assignment in this guide was made with this setting.

**What does "proportionally" mean?** The program splits each category between the two groups **in proportion to the sizes of the groups**. If the two groups are the same size, the same number of people from each category go to each group. If the groups are of different sizes (for example 30 and 20 people), proportionally more people go to the larger group. If the people do not divide exactly, rounding leaves a difference of at most one person between the groups.

In the sample, the 27 men assigned to groups were split 14 and 13 between the two groups, and the 27 women 13 and 14. 27 is an odd number, so it cannot be split exactly in half; that is where the difference of one person comes from.

<!-- çapa: when-to-tick -->
**When should the box be ticked?** When you want the shares of a variable with categories to be exactly the same in the two groups. For example, if you think gender will strongly affect the outcome, tick it for Gender. Even if the box is not ticked, the variable is balanced, but small differences between the shares may remain.

<!-- çapa: when-not-to-tick -->
**When should it not be ticked?** For variables with many categories, or with few people in their categories. If you tick the box for more than one variable, the program shares out every combination of these variables separately (for example Gender and City together make 2 × 5 = 10 small subgroups). If some subgroups are left with few people, the program merges the small ones and says so on the Result screen. If no subgroup is large enough, proportional distribution is not possible; the variable is still balanced together with the others, and the Result screen reports this with a warning. So use the box for the one or two most important variables only.

On the Result screen, {{distributed proportionally}} is written next to the variables that were distributed proportionally. For the details, see [docs/guide.md](guide.md#26-stratification-and-proportional-allocation).

### 4.4 Other situations on this step

The following situations do not come up with the sample file. To show them, we changed the sample file. In each of them, the [[Continue]] button may stay disabled until you answer the question on the screen; the text next to the button tells you what to do.

**The decimal separator question.** If the point or the comma in the numbers of a column could mean two things, the program asks. For example, in Turkish 12.000 means "twelve thousand"; in English it means "twelve".

![Decimal separator question on the Income row: twelve thousand and twelve buttons](user-guide/images/varyant-ondalik.png "Step 2: The decimal separator question")

*A copy of the sample file, changed to show this situation.*

① The question looks like this: {{The Income column contains 12.000. Is this twelve thousand or twelve?}} You are the one who knows what this number means in your file. Press the button of the right reading ([[twelve thousand]] or [[twelve]]). The choice applies to all numbers in the column. You cannot continue without choosing: {{Make a choice for the Income column.}}

If some numbers in a column use a point and others a comma, the program does not ask but reports an error. Then either turn this variable off, or correct the file in Excel and choose it again.

**The "Other" suggestion.** If a variable with categories has categories that very few people have, the program suggests putting them together under the name "Other".

![Other suggestion on the City row: two rare categories will be treated together, with the Keep separate link next to it](user-guide/images/varyant-diger.png "Step 2: The “Other” suggestion")

*A copy of the sample file, changed to show this situation.*

① In this copy two more categories were added to the City column: {{2 rare categories (Kars, Artvin) will be treated together as “Other”.}} Categories with one or two people are hard to balance; treating them together makes balancing easier. The suggestion is applied by default. ② If you want to keep the categories separate, press the [[Keep separate]] link. The merging is used only in the calculation: on the Assignment sheet of the Excel file, the people's original values (Kars, Artvin) stay as they are. A category in your data written exactly as the Turkish “Diğer” counts as this same “Other” category; in assignments made with Equiset v0.4.0, a category written exactly as “Other” does too.

**A column with the same value for everyone.** If everyone has the same value in a column, that variable does not tell the two groups apart; there is nothing to balance.

![Branch row: the switch is off and faded, with an explanation next to it and an information box below](user-guide/images/varyant-sabit.png "Step 2: A column with the same value for everyone")

*A copy of the sample file, changed to show this situation.*

A Branch column with the same value for everyone was added to this copy. ① The row says {{Same value for everyone.}} ② The switch is off and faded; it cannot be turned on. ③ An information box appears below: {{Everyone has the same value in the “Branch” column; this column adds nothing to the balancing.}} You do not need to do anything.

If a column has a single value and empty cells (for example a Scholarship column in which only “Yes” is written), the empty cells count as missing; if the empty cells mean another value (for example “No” or 0), write it in the file explicitly.

**A column that looks like an ID number.** In some columns every person has a different value, but these columns are not the column identifying participants: a national ID number, a phone number, long student numbers, or full names and e-mail addresses in a small list. The program treats two kinds of columns as looking like ID numbers: number columns whose values are all different, without decimals and at least 9 digits long; and category columns in which each category belongs to only one person. Such a column comes turned off, that is, it is not balanced. Rows that are off have a box that chooses whether the variable is shown in the APA table; for this column the box comes unticked and the row gives the reason: {{Every value in this column belongs to only one person; showing it in the table could identify people, so it starts turned off.}} There are two reasons. Balancing a random number adds a meaningless condition to the groups and weakens the balance of the real variables. And because every value in this column belongs to only one person, people could be identified if the column were shown in the table; the APA table goes into your article. If the program got it wrong, you can change both: if you turn the switch on, the variable is balanced and enters the table; if you leave the switch off and tick the box, the variable is not balanced but is shown in the table. When you use settings from a previous study, each column comes with the choice saved in those settings.

**The question about the column identifying participants.** When you use settings from a previous study (see 8.2) and the new file has a second column that could identify the participants, the program asks which one to use.

![The question about the column identifying participants: ID and Student No buttons](user-guide/images/varyant-kimlik.png "Step 2: The question about the column identifying participants")

*A copy of the sample file, changed to show this situation.*

A Student No column was added to this copy. ① The question: {{Which column identifies the participants: “ID” or “Student No”?}} ② Press the button of the column that identifies the participants ([[ID]] or [[Student No]]). Both columns stay off, that is, they are not balanced. You cannot continue until you have chosen: {{Choose the column identifying participants.}}

**A new variable with previous settings and Confirm.** When you use settings from a previous study, the program matches the settings by column name. The banner {{Previous settings applied.}} appears above the list. If the file has a column that was not in the previous study, the program asks you to confirm it.

![The Previous settings applied banner](user-guide/images/sablon-bandi.png "Step 2: The Previous settings applied banner")

![Pretest row: the New badge and the Confirm button](user-guide/images/sablon-satiri.png "Step 2: The row of the new variable")

*A copy of the sample file, changed to show this situation.*

In this copy there is a Pretest column that was not in the previous study. ① The banner: {{Previous settings applied. This file has 1 new variable; review and confirm.}} ② Next to the name of the new column there is a [[New]] badge. ③ Review the column's type and switch, then press [[Confirm]]. In this example Pretest is still shown as [[9 categories]]; first make it Number with [[change type]] (see 4.2<!-- çapa: pretest-score -->), then confirm. You cannot continue while there is an unconfirmed variable: {{Confirm 1 new variable.}}

After choosing the variables, press [[Continue]]. To go back and change something, every step has a [[Back]] button.

## 5. Step 3 · Groups

On this step you set the names and sizes of the groups.

![Groups screen: the name and number of people of the two groups, the Split equally button, the Advanced section and the Create groups button](user-guide/images/gruplar-ekrani.png "Step 3: Groups screen")

Below the heading it says how many people can be assigned to groups: {{55 people can be assigned to groups.}}

- ① The names of the groups: Treatment and Control by default. You can write any names you like (for example Intervention and Waiting list). The names cannot be empty, the same as each other, or "Not assigned" (details: FAQ).
- ② The number of people in each group. Each group needs at least 2 people. The total of the two groups cannot exceed the number of people who can be assigned. The groups do not have to be the same size.
- <!-- çapa: split-equally -->
  ③ [[Split equally]]: splits the people equally between the two groups. If the number of people is odd, one person is left over: {{1 person will not be assigned to any group (chosen at random).}} This person is marked in Excel as not assigned to a group.
- ④ [[Advanced]]: three extra settings (below). The defaults suit most studies.
- ⑤ [[Create groups]]: starts creating the groups.

> [!IMPORTANT]
> Be sure of your settings before you create the groups. Create the groups once for each study and use the result you get (see 6.3<!-- çapa: this-study -->).

> **Check before you create the groups**
>
> - [ ] **Variables that are on:** only variables that could affect the outcome should be on; more variables than necessary make balancing harder (see 4.1<!-- çapa: which-variables -->).
> - [ ] **Types:** amounts should be Number, names categories; if wrong, correct them with [[change type]] (see 4.2<!-- çapa: number-or-categories -->).
> - [ ] **Proportional distribution boxes:** tick the box only for the one or two most important variables (see 4.3<!-- çapa: when-not-to-tick -->).
> - [ ] **Group sizes:** at least 2 people in each group; the total cannot exceed the number of people who can be assigned. If the number of people is odd, [[Split equally]] leaves one person out of both groups (see Section 5<!-- çapa: split-equally -->).
> - [ ] **Balance strictness:** if you want tighter balance, decide now; the smaller the value, the more similar the groups, but it may take longer (see 5.1<!-- çapa: balance-strictness --> and 6.3<!-- çapa: next-study -->).

### 5.1 Advanced

![The Advanced section open: balance strictness, people with missing information and seed](user-guide/images/gruplar-gelismis.png "Step 3: The Advanced section")

<!-- çapa: balance-strictness -->
① [[Balance strictness (pₐ)]]: chooses how similar the groups will be. There are three options: [[0.05]], [[0.01]] (default) and [[0.001]]. The explanation below it, for 0.01: {{Looks for an assignment as balanced as the most balanced 1% of random assignments.}} Do not confuse this value with the p values in the result table; they are two different things. Details: [docs/guide.md](guide.md#3-choosing-p_a).

<!-- çapa: missing-people -->
② [[People with missing information]]: chooses what happens to people who have an empty cell in one of the variables that are on. Which one suits when: [docs/guide.md](guide.md#4-missing-data-methods).

- [[Include]] (default): {{Missing numbers are filled in with the mean; missing values in categorical variables form a separate “Missing” category. Everyone can be assigned to a group.}} The empty cells are filled in only for the calculation; the values in Excel do not change. A category in your data written exactly as “Missing” (or as the Turkish “Eksik”) counts as the same “Missing” category as the empty cells in assignments made with Equiset v0.4.0.
- [[Exclude]]: people who have an empty cell in one of their variables that are on are not assigned to any group. In Excel the group of these people is "Not assigned". With this option the number of people at the top of the screen goes down, and it says how many people will be left out for this reason.

<!-- çapa: seed -->
③ [[Seed]]: the number random selection starts from. The program generates a long (up to 20 digits) random number by itself every time it opens; you do not need to do anything. {{The same file, the same settings and the same seed always give the same groups. The seed is written to the Excel file.}} [[Copy]] copies the number to the clipboard. [[New seed]] generates a new number. Type the number by hand only when you are reproducing an assignment (see 8.1).

The [[Save settings as a template]] link at the bottom of the section saves these settings to a file (see 8.2).

## 6. Steps 4–5 · Creating and Result

### 6.1 Creating

When you press [[Create groups]], a waiting screen shows the elapsed time (in seconds) and a [[Cancel]] button; if you cancel, you return to the Groups screen with your settings kept. More people or variables, or a smaller balance strictness, can make it take longer. When it is finished, the Result screen opens by itself.

### 6.2 The Result card

The pictures and numbers in this section come from the sample assignment ([[Seed]] 20261216); with your own seed they will be different, which is normal (see Section 2<!-- çapa: sample-assignment -->).

![Result screen: the verdict heading, the group sizes, the Download Excel button, the link for saving the settings, the list of variables and the Detailed balance report](user-guide/images/sonuc-karti.png "Step 5: Result screen")

① The heading says in one sentence how similar the groups are:

- If the two groups are very close on all variables that are on, the heading is green and says ● Groups are balanced.
- If there is a small difference on some variables, the heading shows an orange ▲ and on how many variables there is a difference. In this example: {{▲ Small difference on 3 variables}}

② The number of people in each group: {{Treatment 27 people · Control 27 people · 1 not assigned}}

If [[Exclude]] is selected and there are people with missing information, the line below says how many people were not assigned to groups and because of which missing variables; for example: {{Because of missing information, 5 people (9% of the list) were not assigned: Age 3, Education 2.}} If some people were also left out at random because the two groups together are smaller than the number of people who could be assigned, this is added at the end of the same line: {{The other 2 people were left out by random selection because the two groups together are smaller than the number of people who could be assigned.}}

③ [[Download Excel]]: downloads the result file (see Section 7). After the download, {{Downloaded.}} appears below the button.

<!-- çapa: download-result -->
> [!WARNING]
> **Be sure to download the result file;** if you close the page, the result is lost.

④ [[Save these settings for the next study]]: saves the settings to a file (see 8.2).

⑤ The list of variables: one row for each variable that is on. The badge on the right of the row shows the state of that variable:

- ● Balanced (green badge): the two groups are very close on this variable.
- [[▲ Small difference]]: there is a small difference between the two groups. A sentence below it describes the largest difference on that variable. For example, for City: {{The category “Bursa” is slightly more common in the Treatment group (19% / 11%).}} For Age the card says: {{People with an empty “Age” value are slightly more common in the Control group (7% / 4%).}} This is the largest difference on Age. There is also a small difference in the mean age (44.08 and 41.96); you can see it in the summary list of the chart and on the Age row of the chart (see 6.4<!-- çapa: chart-rows -->). To see all the differences on a variable, look at the chart or the table.
- Variables that were distributed proportionally have no badge; {{distributed proportionally}} is written next to the name (in the example [[Gender · distributed proportionally]]).

⑥ [[Detailed balance report]]: the chart, the APA table, the detailed table and the technical summary. Click it to open it (below).

At the bottom of the screen there is a button and a link. The [[Back to settings]] button goes back to the Groups screen. [[Start with a new file]] starts again from the beginning; if you have not downloaded the result, it warns you first.

### 6.3 What does ▲ Small difference mean, and what should you do?

In the sample assignment there was a small difference on three variables: City, Education and Age. This does not mean that the program failed.

"Small difference" means that the standardized difference between the two groups is 0.1 or larger, in the positive or the negative direction (for example, 0.210 and −0.170 are both small differences). Differences below 0.1 in both directions count as negligible. In random assignment small differences can always occur. Especially when there are few people and many categories (in the example 54 people and five cities), even one or two people changing places moves a share by a few points. The program has found an assignment accepted with the balance strictness you chose; the ▲ mark is information only.

The screen says so too: {{This small difference is not a problem for most studies. If this variable is very important to you, use “Distribute each category proportionally between the groups” in your next study.}}

What should you do?

- <!-- çapa: this-study -->
  **For this study:** use the result as it is. Do not create the groups again because you do not like the result, and do not look for a "better" result with [[New seed]]. Doing so breaks the guarantee that random assignment provides (details: [docs/guide.md](guide.md#51-the-rule-and-its-rationale)). If you made a genuine mistake (wrong file, wrong column type, wrong group size), you can correct it and create the groups once more; write in your report what you did and why.
- <!-- çapa: next-study -->
  **For the next study:** if you want tighter balance on a variable, decide this before you create the groups. If it is a variable with categories, tick the proportional distribution box (see 4.3<!-- çapa: when-to-tick -->). Or choose a smaller balance strictness (see 5.1<!-- çapa: balance-strictness -->).

### 6.4 Reading the balance chart

When the [[Detailed balance report]] opens, you first see the heading of the chart and a summary of the small differences. The chart itself is in the [[Detailed chart]] section.

![Summary of the balance chart: the heading sentence, the list of rows with a small difference, one sentence for the other rows and the closed Detailed chart section](user-guide/images/sonuc-grafik-ozeti.png "Step 5: Summary of the balance chart")

① The heading says the same as the verdict on the Result card: {{There is a small difference between the groups on 3 variables; details below.}}

- ② The list gives the rows with a small difference in the same order as the chart; each row says in which group the difference lies and gives the values of the two groups: {{City · Istanbul: Higher in the Control group (Treatment 22.2% · Control 29.6%)}}. The row of a missing indicator is written with the name of the variable: {{People with an empty “Age” value: Higher in the Control group (Treatment 3.7% · Control 7.4%)}}. The list has at most 10 rows; for the rest it says "and N more rows (in the detailed chart)".
- ③ The other rows are summed up in one sentence: {{On the other 5 rows of the chart the two groups are very close.}}
- Small differences in proportionally distributed variables do not enter the list. If there is such a difference, a gray line appears at the end: "Small unavoidable differences remain in the proportionally distributed variables because people could not be split exactly; you can see them in the detailed chart."
- ④ [[Detailed chart]]: click it to open the chart.

The [[The same information in the table below]] link at the very bottom takes you to the same numbers in table form.

How to read the chart in detail: [docs/guide.md](guide.md#67-reading-the-balance-chart).

In the section that opens, you first see two lines of explanation, then the chart:

![Balance chart: dots and triangles showing the difference between the two groups for each variable and category, a shaded band, and the Difference, Treatment and Control columns](user-guide/images/sonuc-grafik.png "Step 5: Detailed chart")

① The sentence above the chart sums up how to read it: {{The closer a dot is to the middle line, the more similar the two groups are on that variable. Shaded area: negligible difference.}} The line below it explains the triangle: {{▲ small difference (|difference| ≥ 0.1)}}.

- <!-- çapa: chart-rows -->
  Each row is a variable or a category. ② For variables with categories, such as City, each category has its own row (Istanbul, Izmir, …).
- ③ The shaded band in the middle is the zone of negligible difference ([[negligible difference (±0.1)]]). Blue dots inside the band: the two groups are very close on that row.
- Orange ▲ triangles outside the band: there is a small difference.
- ④ Direction: the left half means [[Higher in the Treatment group]], the right half [[Higher in the Control group]]. For example, the triangle for Bursa is on the left: there are more people from Bursa in the Treatment group.
- ⑤ The columns on the right give the numbers: [[Difference]] (the standardized difference), then the values of the two groups. For number variables the mean is given, for categories the percentage. The Difference column has no sign; it gives only the size of the difference, and the position of the dot shows its direction. The signed difference (SMD) is in the APA table (see 6.5).
- A screen reader reads each row in words: the difference, the direction and the values of the two groups. For example: {{City, Istanbul: small difference; difference 0.170; Higher in the Control group (Treatment 22.2%, Control 29.6%).}}
- The Age · missing row compares the share of people whose age is empty.
- Proportionally distributed variables appear at the very bottom, under a separate heading ([[PROPORTIONALLY DISTRIBUTED VARIABLES]]).
### 6.5 The APA table and copying

Below the chart there is a table in APA 7 style that you can put in your article.

![APA table: the choice of significance level, the choice of language, the Copy table button and the table headed Table 1 with its note](user-guide/images/sonuc-apa.png "Step 5: APA table")

① [[Significance level (α)]]: chooses the level the Decision column is written for: [[0.05]] (default), [[0.01]] or [[0.001]]. This choice changes only the APA tables; the groups do not change. The APA sheets of the Excel file are written with the level selected at the moment you download.

② Choose the language and decimal separator of the table: [[Turkish, comma]], [[Turkish, point]] or [[English]]. In the English interface the table opens in [[English]]. This choice changes only the table on the screen and the copied table.

③ [[Copy table]]: puts the table on the clipboard with its formatting. When you paste it into Word, italics and rules are kept.

④ The table: for each variable, the values of the two groups, the test, the Decision, *p* and the SMD (standardized difference). For number variables the English table shows *M* (*SD*), the Turkish table "Ort. (SS)". The Decision column compares the *p* value with the level you chose: “Significant” or {{Not significant}}. The note below the table explains the abbreviations and tests. Variables that were distributed proportionally and variables that were not used for balancing are linked to their own footnotes by a small letter next to their names; the footnote says what that letter means. The letters are given in the order of the table: the first footnote in the table is "a", the second "b". So the same letter may not mean the same thing in every table.

Do not decide "the groups are equal" or "they are not" from the Decision column or the *p* values. The note of the table says so: {{Because groups were formed by rerandomization, p values are descriptive; balance is shown by the SMD.}} The note also reminds you that *p* values tend to be high for balanced variables, while for variables not used for balancing about α of the tests are expected to be significant even when there is no true difference. Judge the balance by the SMD column. Details: [docs/guide.md](guide.md#27-standardized-mean-difference-smd-and-the-01-threshold), [docs/guide.md](guide.md#28-the-secondary-role-of-the-p-value-in-the-balance-report) and [docs/guide.md](guide.md#62-balance-report-sheet).

Below the APA table there is a detailed table ([[Table]]) with the same numbers; each row gives the variable, the category, the values of the two groups, the SMD, *p* and the test used.

### 6.6 Technical summary

At the very bottom of the detailed balance report there is a one-line technical summary.

![The technical summary line and the seed at its end](user-guide/images/sonuc-teknik-ozet.png "Step 5: The technical summary line")

The values on this line concern the method; you do not need to read them and can skip them. If you are curious, in short: M is the total measure of imbalance between the two groups in the assignment found; the threshold a is the largest imbalance that will be accepted; pₐ is the balance strictness you chose; draws is the number of random assignments the program tried until it found the accepted one; r and "nominal" are technical details of the method. The meaning of each is in these sections: for M and r [docs/guide.md](guide.md#23-mahalanobis-distance); for the threshold a [docs/guide.md](guide.md#24-the-distribution-of-m-and-the-threshold-a); for pₐ [docs/guide.md](guide.md#25-the-acceptance-probability-p_a); for draws [docs/guide.md](guide.md#22-rerandomization); for "nominal" [docs/guide.md](guide.md#62-balance-report-sheet). What matters is ① the seed at the end of the line (in the example 20261216). You need this number to reproduce the assignment. The number is also written on the Parameters sheet of the Excel file.

If there are warnings about the assignment (for example if proportional distribution was not possible), a list of warnings appears below the technical summary.

## 7. The Excel output

The [[Download Excel]] button downloads a file named `equiset-result-<file name>-<date>.xlsx`. For the sample file the name is `equiset-result-equiset-sample-2026-12-16.xlsx`. If you chose a significance level other than 0.05 for the APA table, this level is added to the end of the file name; for example `-alpha-0.01` for 0.01. The file is written in the language of the interface at the moment you download it; in the English interface it has five sheets:

| Sheet | What is it for? |
| --- | --- |
| **Assignment** | Your file, with all its columns and rows. Four columns are added on the right: Row number (the row number in Excel), Group (the assigned group or "Not assigned"), Stratum (the subgroup in proportional distribution) and Reason not assigned (for people not assigned to a group). You read the groups from this sheet. |
| **Balance report** | For each variable and category that is on, the values of the two groups and their differences. The Excel version of the detailed table on the screen. |
| **Parameters** | The record of the assignment: Equiset version, input file, all settings, seed, date. Needed to check and reproduce the assignment. |
| **APA Tablo** | The APA table in Turkish, with a decimal comma. |
| **APA Table** | The APA table in English, with a decimal point. |

If the group names are the default pair, each APA sheet uses its own language's names: Deney and Kontrol in APA Tablo, Treatment and Control in APA Table. Names you gave yourself stay the same on both sheets.

There are two reasons for not being assigned: "Missing data" (a person with an empty variable that is on while [[Exclude]] is selected) or "Left out at random" (a person left out at random because the two groups together are smaller than the number of people who could be assigned). A detailed description of the sheets: [docs/guide.md](guide.md#6-the-result-file-and-the-parameters-sheet).

> [!WARNING]
> **The result file contains personal data.** The Assignment sheet contains your whole participant list: the names, numbers and other information in your file. Keep this file as carefully as your participant list:
>
> - Follow the data storage rules of your institution and your ethics committee.
> - Keep the file in an encrypted folder or in a secure place approved by your institution. Do not send it by unencrypted e-mail; do not put it in public shared folders.
> - For tables you will publish or share, use only the APA sheets or the table you copied from the screen; they contain no personal information.
> - Archive an unchanged copy of the file you downloaded. Do not open this copy in Excel and save it: Excel rewrites the file and can corrupt some values on the Parameters sheet. Use a separate copy for inspecting and working.

The settings file (see 8.2) does not contain the rows of the people. It contains only column names, settings, group names and the names of merged categories.

## 8. Reproducing an assignment and reusing settings

### 8.1 Reproducing an assignment

Equiset always produces the same result from the same input. To reproduce an assignment (for example at the request of a reviewer or an auditor), five things must be the same:

1. The same Equiset file: for this assignment `equiset-v0.4.0.html`. Keep the HTML file you used together with the result file.
2. The same participant file (the same sheet and header row).
3. The same settings on the Variables step: the variables that are on, their types, the proportional distribution boxes, the decimal and "Other" choices.
4. The same settings on the Groups step: group names, numbers of people, balance strictness, people with missing information.
5. The same seed.

All of these are written on the Parameters sheet of the result file. Take the seed from the technical summary or from the Parameters sheet and enter it in the [[Seed]] field.

**Reproducing is not the same as trying again.** Reproducing means getting the same result again with the same seed; it is for checking. Not liking the result and trying again with a different seed, on the other hand, must not be done (see 6.3<!-- çapa: this-study -->). If you create groups a second time with the same file in the same session, or press [[New seed]] after the groups have been created, the program warns you about this.

### 8.2 Saving and reusing settings

You can save your settings to use them in a next study or for reproduction. There are two ways:

- On the Groups screen, [[Save settings as a template]] at the bottom of the [[Advanced]] section.
- On the Result screen, [[Save these settings for the next study]].

Both download a small settings file named `equiset-settings-<file name>.json`. This file contains the settings of the Variables step (by column name), the balance strictness, the choice for people with missing information and the group names. **The numbers of people in the groups and the seed are not written to the settings file;** enter them yourself on the Groups screen every time.

To use the settings, press the [[Use settings from a previous study]] link on the File screen and choose the settings file. Instead of a settings file you can also choose a result Excel file you downloaded earlier; the program reads the settings from its Parameters sheet. Once chosen, the screen says {{Settings from a previous study will be used}}; to change your mind, press the [[Cancel]] link next to it. Then choose your participant file.

On the Variables screen the settings are applied by column name, and {{Previous settings applied.}} appears above the list. If the file has a new column, you are asked to confirm it (see 4.4, “A new variable with previous settings and Confirm”). If a column from the previous study is not in the new file, the banner says so too. Even when the settings are applied, review every screen.

## 9. Frequently asked questions and troubleshooting

### File

**It says the file could not be read.** The file may be damaged or may not be a real Excel file (for example a text file whose extension was changed). Open the file in Excel, save it as xlsx with "Save As" and choose it again.

**It says the file is empty, or the number of people is wrong.** The wrong sheet may have been read; if the file has more than one sheet, choose the right sheet with [[change]] next to the sheet name. If the headers are not in the first row, change the header row (see Section 3<!-- çapa: header-row -->). Completely empty rows are not counted.

### Variables

**The Continue button is faded and I cannot press it.** The text to the left of the button gives the reason. For example, on the Variables step a question has not been answered, a new variable has not been confirmed, or no variable is on. On the Groups step a group name or number of people is not valid; the text below the field says what is wrong.

**A column comes turned off.** The program turns some columns off by itself: the column identifying participants, date columns, columns with the same value for everyone and columns with many different text values (for example full names). If a variable you want to balance is off, turn its switch on and check its type.

**A {{… different categories}} warning appears.** When the program balances a variable, it counts each category as a separate balance condition; a column with 23 categories means more than twenty separate conditions. As the number of conditions grows, the program may keep each of them less tight, and every variable, including this column, is balanced more loosely. Before turning this variable on, consider merging the categories with few people in your file (for example under “Other”), or leave this variable off.

**It says no column identifying participants was found.** If the program could not find a column that identifies the participants, they are identified by their row number in Excel. If you have such a column, choose it with the [[change]] or choose link.

**It says the same ID appears more than once.** The same value appears on more than one row in the column identifying participants. The message gives the row numbers. Check that the same person is not entered twice in your file, correct the IDs and choose the file again.

**It says points and commas are mixed in a column.** Some numbers use a point as the decimal separator and others a comma. Bring this column to a single format in the file and choose it again, or turn this variable off.

**It says values that are not numbers will be counted as empty.** A column of type Number contains texts such as "none" or "-". These cells count as empty. If it really is a text, correct it; if it means empty, you do not need to do anything. If [[Exclude]] is selected under “People with missing information”, these people are not assigned to groups and are counted under that column in the missing-information summary on the Result screen.

### Groups and result

**It says no assignment can reach the required balance.** In one of the variables you chose, a value is held by only a few people (for example a few empty cells, or a category only a few people have). These people cannot be split evenly enough between the two groups, so no assignment can meet the balance strictness you chose. The program tells you this before it starts searching. The message names the variable and says what you can do, for example set the balance strictness to 0.05 or turn the variable off. Follow one of its suggestions and create the groups again. If other variables have the same problem, the message lists them too.

**It says no sufficiently balanced groups were found.** The program could not find an assignment with the balance strictness you chose. The message first suggests setting the balance strictness to “0.05”: in the [[Advanced]] section choose [[0.05]] and create the groups again. If the problem persists, try turning off variables that have small categories or empty cells. If the groups were already created with 0.05, the message does not suggest “0.05” and only suggests turning these variables off.

**There is an error about a group name.** Group names cannot be empty, cannot be the same as each other and cannot be "Not assigned". The text below the field says which one it is.

**There is an error about the number of people.** Each group needs at least 2 people, and the total of the two groups must not exceed the number of people who can be assigned. If [[Exclude]] is selected, people with missing information are subtracted from this number; to split the numbers equally again, press [[Split equally]].

**It says proportional distribution was not possible.** In the variable you wanted to distribute proportionally, some categories have so few people that the people could not be split between the groups category by category. The variable was still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables (see 4.3<!-- çapa: when-not-to-tick -->).

### Saving and privacy

**Does my file go to the internet?** No. Equiset makes no network requests. Your file is read on your computer, and the result is produced on your computer.

**I closed the page without downloading the result.** The result is lost. You can reproduce the same assignment with the same file, the same settings and the same seed (see 8.1). If you do not know the seed, you need to make a new assignment; write this in your report.

### Error messages

**There is an error code on the screen (in capital letters, for example IC_HATA).** Reload the page and try again. If the problem persists, note down the code and the message and report them.

## 10. Short glossary

- **Variable:** a column in your Excel file (such as Age or Gender).
- **Balancing:** making the two groups similar on a variable. For numbers, bringing the means closer; for categories, bringing the shares closer.
- **Number:** a variable whose size means something (age, score, income).
- **Category:** a value of a variable that is a name or a class (Female/Male, city names, school codes).
- **Proportional distribution:** sharing out each category of a variable with categories between the two groups in proportion to the group sizes. In the method guide it is called "stratification".
- **Column identifying participants:** a code or number unique to each person (ID). It is not balanced.
- **Balance strictness (pₐ):** the setting that decides how similar the groups will be. The smaller it is, the more similar the groups.
- **Seed:** the number random selection starts from. The same seed, the same file and the same settings give the same groups.
- **SMD (standardized mean difference):** a measure of the difference between the two groups. If it is close to 0, the groups are similar. Differences of 0.1 and above, negative or positive, are flagged as a "small difference".
- **Settings file (template):** a small JSON file that stores your settings. It contains no personal information.
- **Result file:** the Excel file downloaded with [[Download Excel]], which contains the groups and the balance report. It contains personal data.
- **Not assigned:** a person who was not assigned to any group. In Excel their group says "Not assigned".
