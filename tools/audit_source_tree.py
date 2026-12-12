"""Scan reachable Git history for selected publication hazards, without printing values.

This technical inventory does not establish provenance or legal clearance.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

PATTERNS = {
    'personal_path': re.compile(rb'(?i)[a-z]:[\\/]Users[\\/]|[\\/]home[\\/][a-z][a-z0-9_-]*[\\/]'),
    'private_key': re.compile(rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----'),
    'github_token': re.compile(rb'\b(?:ghp_[a-zA-Z0-9]{30,}|github_pat_[a-zA-Z0-9_]{40,})\b'),
    'openai_token': re.compile(rb'\bsk-(?:proj-)?[a-zA-Z0-9_-]{35,}\b'),
    'decompiler_label': re.compile(rb'\b(?:FUN_|DAT_|sub_)[0-9a-fA-F]{6,}\b'),
}
RESTRICTED = {'.exe', '.dll', '.gzp', '.bin', '.dmp', '.zip', '.png', '.jpg',
              '.jpeg', '.webp', '.wav', '.ogg', '.mp3', '.ttf', '.otf', '.flk', '.gti', '.gb2'}

# Reviewed minimal PC aliases, not a general allowance for analysis labels.
# Bind the exception to the exact Git blob bytes and its sole public path.
# Other hazard patterns remain active even for this reviewed document.
# Union of both lanes' exact reviewed path/blob pins; no broader exceptions.
REVIEWED_ATTRIBUTION_LABELS = {'crates/giants-game/src/ripper_primary_turn.rs': {'5f2656262ec4687a9cbb2aea9bfc4548b7b662b981fceae331014002a4a6f3f1',
                                                   'cc40f87c485effeebf7654b46e36c06c0939c2ddec1c05efa8e469922e5407d8'},
 'crates/giants-game/src/ripper_steering.rs': {'fd9d4c969e0366239611982359a37c4c8ecb42642c12310dc54bc5462a345dc9'},
 'docs/MECC_DESCENT_GUARD.md': {'314abf495905a93b662e78674834cac06439378ced9e33b4e1bc856eb2b96760',
                                '878226a742b54851495e1c4c8de62951ab030502d55c460d685fba6c669d0c3c',
                                '8a5e2f5f60606203255e389c489b0ed88ecf69566e77d52321231905e0fc589d',
                                'ec1186bdfc4d82c4a070d6fb6caf83008aa7d97d7446f86f4eb6744a9dd1c75b'},
 'docs/RECONSTRUCTION_METHOD.md': {'07638b2e77f9a2eeb7bd63e55e91c9c0e72f5643dcf536571733f74397b3d94f',
                                   '0cb7e8d16f16186d5552729a1ec077b453a8f0dfea3de16858d1c966edbf6af5',
                                   '0dab2114631cdbdee1414f5151d0295450ecee5db66be95f0aa4913a707f0eef',
                                   '0fc5c80adf51d81f0270c44ba86ddacb7728cc84cef0b6aed6d33ba21aca002c',
                                   '28763ac079e17b02931cc074f17ae85238f9d9d7f87f69d1251d176bbf719b1a',
                                   '2c8a49007d040af5c353ce6921860566a63b61fbb67c95c2a57b7da479567e0d',
                                   '47c224fb1d9581ee570e6399c8a868cf779824a58936242b8b2a4a23d06c2ee5',
                                   '484ac3487d9ce9092f5ac771124701aee131802459afbcda2f3edfd414eb7e13',
                                   '4aa97ef9c6c53297ca4bd7b94099b08401349bc1d42723852af6649f6f6d4df9',
                                   '4f05affbf20c6abc35016e82c276dbb4315d0f16b1315943f813d776bccdf3a3',
                                   '74014108617eae1798deacd3bb76527bbcf437e723b0e7b4634ef7db17268ee2',
                                   '85ac9cb7e1ddf1256cc141adfa4b823f9328cace3c93b13a0b1c5885c38875de',
                                   'a0c4addf0a738b4bf910f9f730d85fd8410c09ffed60c7ba683fd7de201a868a',
                                   'b95db50f67716523141c0bf3d11ccf1928ea2299c48f39fea32501ee09f0c44f',
                                   'bbf89e34ec9cc515385bb66664e978ce79f2ba20d1ec47764e936d95a704fc34'},
 'docs/SYMBOL_NAVIGATION.md': {'c97c0a11b8a46d397caf1e3a452bc9659086e82e419160ba398ad3ab717bfc37',
                                '70fa82a4652d958acd47ceb239829770c1e95a06ac8b894db48d5089d988f498',
                                '051db3423d62e0b494ba39e7aa53840adef7473310c30cc6ca967448b26ffc04',
                                '0c63059b6579e15d4d9a265d1a74958164aacbae8ac373f41b7344ea6f783a4c',
                                '715eeba5c09c251e28aa754842b406c88cd8a7146c26adaf2bb1290758439468',
                                '7ed0000590cb225d3e9622c3f7f81dc9a9171e83bcee5edef88b0b250f6c62f5',
                                '696f923c99440c9ab08cad869fefd54de4814a28c931c274867f37576547cf89',
                                '924148ccebcd12d6c3f6f1c55429afda388f8a727038a32750fa56953edb5e87',
                               '97a7dc98781fc79030a98bc64f719e0a22ec03ed535b45794e66ce5a4ca549e9',
                                'bca5b72473768d8cb5c6a58b78a963ce30fa85f7287901593c5f29f28704f0ff',
                                'f6d93b77aa5a901b486d8b184c60cab8fb2766a080e3cf8f2d998f0185b7fda6',
                                'e4b487aeac80461f60389159b981b43c7b7e5777b30af6731d27154041ae3631',
                                '64d753ba53466fdb363d6aa7d4f4149be21fb5874e4deca99ce88a9113811d18',
                                '1c76ee3041990643a88eac71c00ef1ed603a50878f060e91b6f5fa41fbe51bfc',
                                '8b5d7cb93ceadf1196ab93e4e191e380ca405539cb5b0aabccdd65e31aef3db6',
                                '2c6209f19c2501f04af5e8bedd300add649365585ac3ee4426e8f83fecc0a527',
                                '54f44eb3e522e497078e1aa4eb096d65aa80077816d8f1e7c616db4720485742',
                                'bfc821e2e2ef55caabf6d86ea1bf6c828a55ef72d2af60b40bb9e9689ac50f8b',
                                'b60d231c0acf95fcf24777bd85514376b87ecdcceb0a3a9d940b69b7deffb659',
                                '445a1ee3cac8dd6d68de08ad2fe61b3af2d7288acf546f593fc27e36edf09e4a',
                                '28e3604c59fd21b71869b23fe031e5e1d67366b987d05618776f8d3cd35eed36',
                                'b3563baf928aff1b583ecb41a2dd80472dfefa2ae8d01cbe921ac230184c48c6',
                                '5559448c8901cd330bc0f4ad34db0b9de704344116870dc6bf1a637226d257ae',
                                '5f479681589fc1461eab9ded86dba93f9916c8b0852975d36d2e5738753a5d4e',
                               '57a6c15df729acf8c5d6c12c9cc91c3f3ce7bbb49f25eef3af0c41c8893280c3',
                               'bab1a95dbc653b862c479c1f0d4f02907e542586cbc25c4d5985c86484ef4998',
                               '01e32dd58e2c6046541c1faeb5280bc7ed1c4f4d4a19d0a29aa639420bc40daf',
                               '03e8861c2ecbe4903cf621c55c5db2fb033667893ec92292a22e8bc778b3851c',
                               '0d55775d69b6004163df1693a6a096fbfaef5ccdebcaa97aa98a9655a3c06369',
                               '10095ce35c431a67ebb92a38dfe5657e2ba9f6726a73ee274226d4871a7595bb',
                               '1838eb8ef285d2d6694ae0bad8cf698bce43e4065ad6bbf233e77b50c2bd9164',
                               '1a51cdd4703a5d425c901d99cacd504c620b9c398a0cb0dfe8c92c5d6e8b753c',
                               '222cc399cefc344cf09a604de812bb122cdbecba72d8e7c9f136788674599ef2',
                               '2238304170349433dab36ecf8f1727afc81e7d8e8fd3086d7aaf3e0a59c35777',
                               '225d9984e410f75aacc14d0909df94c3e23186cc55a08501c8b1d0ca2457b4d4',
                               '2c3b3331dfb1987ef99acdc805c98795d167817d25ec23ed2f5522d5313fce71',
                               '31cb1af7881794447c0af562f2ffed0428747a30fcf9e102caa83128029b72de',
                               '38f1549bfb93f66e3db9cc5692d28c3e9ce9f125adeec2ab532098768c9165df',
                               '3a4639af649016925f7e40e0074c93610161ce965d4671457179e584db7afd0d',
                               '3bcb07ec1630417373e0141df1282d84357e28f9e79fc84b1256b72b1d34759e',
                               '3c630d00d511a4255f590c5c25d92e95965f23b1858583b5aef2f66916a5c912',
                               '3fdd90bb86ddfe497ae92e08f4555fe7f43d01d0ec58525b52a99bd57aed84d2',
                               '432dd2cc494e8f0e03ffb55a811f8e0f6bb3b2d99c8c4e748638ba811f02962d',
                               '44e785ab0473ed1100e6f26d1475252f658dce7de8aba1627cb559e1a911f678',
                               '4d9c6df516e0d4ae3d05fd233345f2c4eab68042fec4368ae797a25117aafd44',
                               '55e1e942fb5c0a0c0dea7a15490e1c40c1a497fb4eea09b07a774cf791c44e5d',
                               '5885a61f14fbe0e83d2db9cad27abaed9a5d5596e2471014a69cf0e8ee1b1832',
                               '59317e0dbd9965e3e71770b97a367753556f8b73c1fe6f7efc6c218a915e7cad',
                               '5c74b545f08d84b522c809b3876449bd7efdb542321cb6bfdb4cffc8e718bd12',
                               '5e82c7c946bcbf67d9a9f6819797f1b7e4fe454a4049572f4fbfb2bc649f7aac',
                               '649c65e331b31019c5529089c3a134b48ca0f5e7fa38fab353773800a66fce71',
                               '68be833a7ea484145b14dc1a3b98ed0e093bcfa48e0ebee68da7b522e3e259e8',
                               '6a2c8a08a3d3678d0b9c5b035ab2775fa267a94a33f8a4492fab3a5555c61093',
                               '2238304170349433dab36ecf8f1727afc81e7d8e8fd3086d7aaf3e0a59c35777',
                               '0841b622e3a2fcbb568ecfa343295a1285218a96ae8b8b00ad309982326d2736',
                               '29020fa098f26746f2dc8e3fc585de038c3693bdf42bab05f205ac7fd7218f4b',
                               '67e98798a96ac460d3afcda1fab6d139ec49c948a5d91b3d9af7c216d8065015',
                               '9fd50c038add1f37d5876955b261138a33fda7a568ce79046756671fba08f2a8',
                               '6a6f4cc3338364fd742f50db811993a1709c0ed390d98fc397e847a9f1636a97',
                               '7318289ec0febb0e42994630d51c5ed4fbaa0a877a19c431087f94a3d29cf26b',
                               '73f6c89fb54c84a0d1afde6fecf09b99a8fef464342d94695472a3e9f2c66a94',
                               '7656fa6dea7d487005fb3aa7f52ca5eb68e802ceba88e09ad9a454dcc4bacc50',
                               '7708ab21c2a4d160585947c987754d1d3642419e70c281d5fccf1bec57a5ab0e',
                               '816a22fe27ee50d63ba1112fc44c811dd85a089ca25db342a3c9246d860da5ea',
                               '821c62611732793b89a4fc561cf9624b412a0fbac463594eb75455245ebef702',
                               '8631261df31c821f1b1058169b7d35c72fa368ad7a1b69a68834092d94ba4fe9',
                               '8c9942d8203dea074fa21772306aa572c391baa9ee7793f25b9918df6d023c72',
                               '92bd00ea6e060caa915dffdb9c8df1f6a19c57065e76bfb403ee9fba29623a67',
                               '9fd50c038add1f37d5876955b261138a33fda7a568ce79046756671fba08f2a8',
                               'a1063f01eb56b87bf6ce00a783fddaeb092c1c40bd1f238e7ef5d865424a3917',
                               'aaa4e812aeac37c37de759e17eac26c4f6b2a6ff860bc22310b5d554c3619be5',
                               'ac744379ef67b62ca8bd309c66a61cc4206e8e4ab3b4b7fc52b1c95e2c3cd3ce',
                               'ad285f02a66286912f63334114d7f8fb4e473c80677b5de16fd4df5d8b8efa24',
                               'ae3da3f10926a48b01145f7041fa15f956d867d22a6e489f37112e0d0c9b995d',
                               'afb941293abb3d32e8ad9786412ad7313fa74272812fd59b4834c70ecfd8ef2a',
                               'b26f4e3f7a7b03952d2eb8ec7372f605a6a41e1cfd0b75dad41a6bd6b348601c',
                               'b434786fb3d2623c653f9ae6154df0c6665c0853ebf647452bb614fe443900fd',
                               'b497d47f79eb19dd5b3455524821b5f5f7be528f6b730f569d31510aac582432',
                               'bbdbe2d9f091996caed85d59c3805619961c7915c37dc075b35d54a884ef4128',
                               'bda631e89d7dc3dcbf4cfdc5367a7496ffc4a8c8e29baf6b40ab931f61af856a',
                               'ca9102a7b7a15dca9445650493f64ac66ddc0585b274295b388ff873b795ef1f',
                               'cc1455ed8f9482f0b38033862bac6ad8e6d5c694ee720eea79d7d6df7a289042',
                               'de47ee624eb38830f889233c0eb6288dac84c2afda13239a5c5ff4fc6f81a89e',
                               'e5e1bb1d18f316137adb758d97c16f5fb7ad11ae4430292472b48c9e8c6c7a89',
                               'f1ddb3f0b5d77a3402f1754c5462c3d40917f4ed233c7836b0adb74c447975fa',
                               'f2776022fa2db7dbb90551368f5867882e5e7855d00c9cf2f46f603a2d7b65e3',
                               'f7e4796f4304094585f3888c7ecc41a3ffaed9feb51ed56be75ce5dc4a464270',
                               'fec0bcb9d32839696060f3d3d3ed4c24ac2d15f49e923a271613cfb9edf3939c',
                               'ff17acf1136bcda4a7ab43810f0cec702b34b0caee3ffd8c71142484a174ab3d'}}
# Exact concurrent Delphi index and its main merge: reviewed parents plus
# qualified navigation prose only. No corpus or new attribution confirmation.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    # Reviewed bounded actions0/3 continuation; no new native identity.
    '1c76ee3041990643a88eac71c00ef1ed603a50878f060e91b6f5fa41fbe51bfc',
    # Reviewed concurrent bounded Kabuto navigation and merged de-duplicated index.
    '6d506967455af6c6aa18626584b075efbe1831985cf84cffda296f2e95363f47',
    '8b5d7cb93ceadf1196ab93e4e191e380ca405539cb5b0aabccdd65e31aef3db6',
    'db7592a7124624fc87f2c18ab1f8bc42c75cbf24af68d6fb7a156d3e65d3d099',
    '3d9a46639e6fc0f77501d669a006ed6f54558db7ae68a388b4717c8a737c2f24',
})
# Reviewed merged navigation prose; existing minimal aliases and statuses retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('67e98798a96ac460d3afcda1fab6d139ec49c948a5d91b3d9af7c216d8065015')
# Reviewed main/NPC merge: the existing unknown corpse/animation search routes,
# unchanged minimal aliases and concurrent Kabuto prose; exact Git blob only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('bfc821e2e2ef55caabf6d86ea1bf6c828a55ef72d2af60b40bb9e9689ac50f8b')
# Exact merged navigation blob. The diff against the reviewed main index adds
# only the previously reviewed unknown retirement and animation search routes.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('274ad2446e958c656107abfed4535dbfdb298773a42054eba0f0b580b2899d82')
# Reviewed PR37 synthetic merge retains the NPC routes and adds the existing
# qualified Kabuto frame link. Exact normalized Git blob at this sole path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('7dba0f780b4deb9065b6bbccf61eb8a37f5f091cc22d20161240dadd76866701')
# Reviewed concurrent main navigation and its older pub-free variant. Existing
# minimal aliases and qualified attributions only, at this exact path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'cba1fa732b9b9b65760ae58993108697bde4188bc7cf1420d2b9bde9978f36e1',
    '06b5eca8094f8cd1b860539ff5a09383dced4f4c0ef8702e3dbf84df2d76369d',
})
# Reviewed concurrent variants: bounded Kabuto policy link and three explicitly
# unknown Delphi/startup navigation routes. Existing aliases, no corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'b60d231c0acf95fcf24777bd85514376b87ecdcceb0a3a9d940b69b7deffb659',
    '54f44eb3e522e497078e1aa4eb096d65aa80077816d8f1e7c616db4720485742',
})

# Reviewed index revision: one unknown Kabuto navigation candidate and existing
# minimal PC aliases only. Exact normalized Git blob and sole path; no corpus.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('630f5f7c50c1127f43091993623584334b4cf49e2967afb5f3e709574d267f2a')
# Reviewed one raw ELF navigation spelling with explicit unknown attribution,
# no assigned signature/ABI, plus the existing minimal aliases; sole exact path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('d99403e6e5da2cf1c07ee6440450d7a3d17bcaf5ba623d4eff8ffac477c880d8')
# Reviewed one additional owned-feedback source link on the same explicitly
# unknown Kabuto navigation route; existing minimal aliases, no corpus/ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f12884a872dd0308b7d40b77d053145b59eacd4d6fba9a2ac9086e082b599ec1')
# Reviewed owned mode/geometry source link on the same unknown parent route;
# no new attribution, original layout or corpus records are published.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('5559448c8901cd330bc0f4ad34db0b9de704344116870dc6bf1a637226d257ae')
# Reviewed bounded common-reaction source link on the same unknown parent
# navigation route; existing aliases retained, no corpus or new attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('cb6657ca2d42847f94211674103bc2e9bf9481d758c162c09a2e2f5f51b27ceb')
# Reviewed concurrent minimal pub-body and shared animation navigation prose;
# qualified statuses and existing aliases only, at this sole exact path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '28e3604c59fd21b71869b23fe031e5e1d67366b987d05618776f8d3cd35eed36',
    'b3563baf928aff1b583ecb41a2dd80472dfefa2ae8d01cbe921ac230184c48c6',
})
# Reviewed additional minimal entry-pose and retirement navigation routes;
# explicit unknown statuses and no raw records or prototype layout import.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '51530a263a66b2e0229ac80b7f17e4c032b568213f76d74a9fa4f1f2502c730c',
    'efe9c66cabd03f388efc4578ca474a6b83fcf7f55008c833c643e323ecbacf1b',
})
# Reviewed concurrent minimal navigation revisions: qualified marker/held-pose
# and pub-body source routes only, without raw corpus or imported layouts.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'f253f1706804f8a0ba0e0332c87423d9b2978efc231aef8d7cbfea1e8825f22e',
    '255008d2688ae59bb2a4d50cb96c7c8bb0c9519fe2fcc8aeaeab17728cc77b72',
})
# Reviewed merged frame/pub navigation: retained qualified routes and limits.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('7dba0f780b4deb9065b6bbccf61eb8a37f5f091cc22d20161240dadd76866701')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('cba1fa732b9b9b65760ae58993108697bde4188bc7cf1420d2b9bde9978f36e1')
# Reviewed concurrent pub/NPC index union: minimal unknown retirement/clock
# routes retained with their source links and explicit implementation limits.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('274ad2446e958c656107abfed4535dbfdb298773a42054eba0f0b580b2899d82')
# Reviewed owned-frame source link under the existing unknown parent route.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('06b5eca8094f8cd1b860539ff5a09383dced4f4c0ef8702e3dbf84df2d76369d')
# Reviewed minimal Ripper retirement/animation navigation revision, not a corpus.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('7dba0f780b4deb9065b6bbccf61eb8a37f5f091cc22d20161240dadd76866701')
# Reviewed bounded ordinary-policy source link; the parent attribution stays unknown.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('b60d231c0acf95fcf24777bd85514376b87ecdcceb0a3a9d940b69b7deffb659')
# Reviewed concurrent minimal retirement/animation-clock navigation: explicit
# unknown attributions, source links and limits; no raw research records.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('bfc821e2e2ef55caabf6d86ea1bf6c828a55ef72d2af60b40bb9e9689ac50f8b')
# Reviewed concurrent held-pose/marker/world-pose navigation: selected unknown
# source routes only, explicitly excluding prototype layouts and full entry.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('54f44eb3e522e497078e1aa4eb096d65aa80077816d8f1e7c616db4720485742')
# Reviewed action-prefix source link under the existing unknown parent route.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('d576051453116907eda42433c8ccbcc2d2711507d60b2e458774ef1387197f62')
# Reviewed concurrent pub-body navigation update: minimal source links and
# qualified unknown/probable relationships, without raw research records.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('15d087de79951c0ef76ee93f7593f626f2b1ccbc10df0ba56725bb74fd02f205')


# Reviewed minimal navigation aliases in two concurrent history blobs and
# the .14.1 status-only index update; all other hazard rules stay active.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('29020fa098f26746f2dc8e3fc585de038c3693bdf42bab05f205ac7fd7218f4b')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('0841b622e3a2fcbb568ecfa343295a1285218a96ae8b8b00ad309982326d2736')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('bab1a95dbc653b862c479c1f0d4f02907e542586cbc25c4d5985c86484ef4998')

# Reviewed merged minimal symbol index; both lanes and unknown statuses retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('57a6c15df729acf8c5d6c12c9cc91c3f3ce7bbb49f25eef3af0c41c8893280c3')
# Reviewed minimal grab-selector navigation only; unknown attribution and the
# missing ordinary hold/throw consumer stay explicit. Exact blob and sole path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('192ec1b8302dedf7a3578474cdbab8cc439ef9bafa4bea5b1589d1bfd084204c')
# Reviewed concurrent minimal no-target Kabuto navigation revisions only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '4d60d2742be90e72f0c6fa4f139f5141330f6e9bbc78061d1afcb019ab2d0185',
    '8ece7fa3cfca859b9ea9d542d9d1a9c040ff60b4adf428f66a7bc7ad737f3998',
})
# Concurrent minimal index adds process/configuration guard search routes only;
# the existing unknown attribution and no-layout-import qualifications remain.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('5f479681589fc1461eab9ded86dba93f9916c8b0852975d36d2e5738753a5d4e')
# Reviewed combined index retains both lanes and the same unknown guard routes.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('9cc32cf970ac510a77dbca8d772b6e080de0de0e4a1789bbcdf57aa7ca6ae890')
# Reviewed concurrent index revisions: unknown held-placement and pub movement
# search routes, existing minimal aliases and explicit ABI/evidence limits only.
# Exact Git blobs at this sole path; other hazard rules remain active.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '3a208dc7d5a3603ffadd19a396c1b3389ee91617af4043456bb5ba16d0e95d7e',
    '3725a3c659030e18be1c93baa53cfc9761f8b0f41dad63a90586336f72a338ce',
    'df352e4d2e90eadd8957ba0a968b5181d2b3230b986e29a6b2841e679ec97e6c',
})

# Reviewed bounded symbol-navigation prose revisions; existing labels only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('b3563baf928aff1b583ecb41a2dd80472dfefa2ae8d01cbe921ac230184c48c6')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('5559448c8901cd330bc0f4ad34db0b9de704344116870dc6bf1a637226d257ae')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f253f1706804f8a0ba0e0332c87423d9b2978efc231aef8d7cbfea1e8825f22e')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('255008d2688ae59bb2a4d50cb96c7c8bb0c9519fe2fcc8aeaeab17728cc77b72')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('15d087de79951c0ef76ee93f7593f626f2b1ccbc10df0ba56725bb74fd02f205')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f12884a872dd0308b7d40b77d053145b59eacd4d6fba9a2ac9086e082b599ec1')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('d99403e6e5da2cf1c07ee6440450d7a3d17bcaf5ba623d4eff8ffac477c880d8')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('3a208dc7d5a3603ffadd19a396c1b3389ee91617af4043456bb5ba16d0e95d7e')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('3725a3c659030e18be1c93baa53cfc9761f8b0f41dad63a90586336f72a338ce')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('df352e4d2e90eadd8957ba0a968b5181d2b3230b986e29a6b2841e679ec97e6c')


# Reviewed pub cold-owner and common-motion navigation; unknown statuses and
# live collision prerequisites retained, no private table or listing published.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('df352e4d2e90eadd8957ba0a968b5181d2b3230b986e29a6b2841e679ec97e6c')

# Reviewed merged minimal index retains pub and Kabuto unknown search routes.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('3725a3c659030e18be1c93baa53cfc9761f8b0f41dad63a90586336f72a338ce')

# Reviewed pub body-phase navigation with unknown/probable status retained;
# no private table, listing or new confirmed correspondence. Exact sole path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('15d087de79951c0ef76ee93f7593f626f2b1ccbc10df0ba56725bb74fd02f205')

# Reviewed concurrent index adds only seven unknown held-placement navigation
# lines and retains the existing minimal aliases and ABI/evidence limits.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('3a208dc7d5a3603ffadd19a396c1b3389ee91617af4043456bb5ba16d0e95d7e')

# Reviewed combined index retains pub body and Kabuto feedback navigation,
# existing minimal aliases and explicit unknown/probable scope; exact sole path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('255008d2688ae59bb2a4d50cb96c7c8bb0c9519fe2fcc8aeaeab17728cc77b72')

# Reviewed concurrent eight-line unknown marker-start navigation addition;
# existing aliases and explicit startup/ABI limitations retained, sole exact path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f253f1706804f8a0ba0e0332c87423d9b2978efc231aef8d7cbfea1e8825f22e')

# Exact display copy pinned in the gallery manifest at 8c385dc, on a public
# branch. Reviewed as a VP8-only image without embedded metadata. Keep its
# all-reference history review valid before that gallery update enters main;
# this permits neither other images nor another path or modified bytes.
# Reviewed exact concurrent Delphi navigation variants: bounded PC search routes,
# unknown attribution and explicit platform/scheduling limits; no raw listings.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '3d9a46639e6fc0f77501d669a006ed6f54558db7ae68a388b4717c8a737c2f24',
    'db7592a7124624fc87f2c18ab1f8bc42c75cbf24af68d6fb7a156d3e65d3d099',
})

# Reviewed minimal class686 navigation extension; existing aliases retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('924148ccebcd12d6c3f6f1c55429afda388f8a727038a32750fa56953edb5e87')

# Reviewed exact concurrent swimming navigation extension; names remain unknown
# and bounded PC controls do not establish ABI or complete gameplay fidelity.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('715eeba5c09c251e28aa754842b406c88cd8a7146c26adaf2bb1290758439468')

# Reviewed exact mission-death source/comment and methodology revisions. The
# sole added PC alias identifies the independently controlled death predicate;
# these contain no native listing, byte signature or private research payload.
# Concurrent navigation revisions preserve the existing minimal alias lines
# while retaining explicit unknown/probable attribution and fidelity limits.
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-game/src/mission_objectives.rs', set()).add(
    'd8353c591b3bde4e56762137e076e81e2f03e1fb955c592341861d895771bcba')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).update({
    # Reviewed merged death/entry method; existing minimal PC alias unchanged.
    '5dc94851cc034fc9c4865af25ccbc15cfb8e7b86d306729d0e36231476425853',
    # Explicit entry/current-pub follow-up; prior minimal death alias unchanged.
    'c2b89f177329f79ba9618ead45c59ddfc54fcf60047f8a3844fe53bdd9e276db',
    'afe08bdafc0cd1d53d02678ac7966039bddecef9df6d893136a5521e4e08f18c',
    '28a8dc6d6286c7f0519f35b5b9454eedb338ffc1f1484b61000e3bcca3d927db',
})
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'b950e4f5955f11349c3dab304117716ca766230e9af71db53114884f88701a17',
    '6ac97ba04dd0ea6e7da65e6b400d18694dce3df4108d547cc8c2fb5735b72c67',
    '70fa82a4652d958acd47ceb239829770c1e95a06ac8b894db48d5089d988f498',
})

REVIEWED_HISTORICAL_IMAGES = {
    # Reviewed .12.04.1 receipt-bound Bevy display copies; VP8-only bytes.
    'docs/gallery/media/0135ca832344aee782b3c31a85b450cb73d702f3fdbd9180a63edafd6010f632.webp': '0135ca832344aee782b3c31a85b450cb73d702f3fdbd9180a63edafd6010f632',
    'docs/gallery/media/fdf926a4c377bb3f9618fb252d9d45167b663653e8aa3f86eee4ac7e475fc1c2.webp': 'fdf926a4c377bb3f9618fb252d9d45167b663653e8aa3f86eee4ac7e475fc1c2',
    'docs/gallery/media/f9cace32c5f4a6d1f4f0d9716b8edaedc67709919b54c9f46c2d43f37884415e.webp': 'f9cace32c5f4a6d1f4f0d9716b8edaedc67709919b54c9f46c2d43f37884415e',
    # Reviewed concurrent Delphi Bevy display at09ba071, exact metadata-free VP8.
    'docs/gallery/media/d5f16ca67093ff7dcb5b7fd94d2f85ba24a0d8a41954ffd1793b86a15217f893.webp': 'd5f16ca67093ff7dcb5b7fd94d2f85ba24a0d8a41954ffd1793b86a15217f893',
    # Reviewed concurrent Bevy Kabuto entry display at 2612749. Exact VP8-only
    # bytes, visually inspected and pinned by that commit's gallery manifest.
    'docs/gallery/media/e26b1917b0f02308d518b0407c07d27be43ef172908ae13725c7dc9ae5b53f50.webp': 'e26b1917b0f02308d518b0407c07d27be43ef172908ae13725c7dc9ae5b53f50',
    # Reviewed VP8-only Delphi display copy pinned by the gallery at ef62ce1.
    'docs/gallery/media/ff14b46d2426e189957a18106d1061f63f5822275b4bd0ff258016945f69112f.webp': 'ff14b46d2426e189957a18106d1061f63f5822275b4bd0ff258016945f69112f',
    # Reviewed .21.1 Bevy display copies; exact metadata-free bytes.
    'docs/gallery/media/e03acc1df7fffcb6d86b9ab8f8fe039268d093e590c552696e71c2271520b6e8.webp': 'e03acc1df7fffcb6d86b9ab8f8fe039268d093e590c552696e71c2271520b6e8',
    'docs/gallery/media/7a2b84346ff4ad4e780e31b5276e0fb675ef81995004d53871ba228f3af19596.webp': '7a2b84346ff4ad4e780e31b5276e0fb675ef81995004d53871ba228f3af19596',
    'docs/gallery/media/664c3e5a0013e9bf6d9ea4f057fb5d7e12f079383317a6fbd96cfe415d224c6c.webp': '664c3e5a0013e9bf6d9ea4f057fb5d7e12f079383317a6fbd96cfe415d224c6c',
    'docs/gallery/media/ec2f95b6c0bd4c85f31d4e54ff4f194778f91a770e5b59f19e1b133d60baba8c.webp': 'ec2f95b6c0bd4c85f31d4e54ff4f194778f91a770e5b59f19e1b133d60baba8c',
    # Visually reviewed .14.2 Bevy display copies, metadata-free exact bytes.
    'docs/gallery/media/98c5a936b528c4980d1e91f9a0a7348332c91d129acaf65fa544d942a42cf8e4.webp': '98c5a936b528c4980d1e91f9a0a7348332c91d129acaf65fa544d942a42cf8e4',
    'docs/gallery/media/12160950c544ee43d3200d24ce71837fcd19f7d1201817fd3d11bfbef4e19ad3.webp': '12160950c544ee43d3200d24ce71837fcd19f7d1201817fd3d11bfbef4e19ad3',
    'docs/gallery/media/d37b42051b90832de1047252d44456dd0322a1f1022786d6865f510e0928e975.webp': 'd37b42051b90832de1047252d44456dd0322a1f1022786d6865f510e0928e975',
    # Visually reviewed receipt-bound carried-wife display; metadata-free VP8.
    'docs/gallery/media/273d6ff5e58cc5d0f9b72042a20f8b665bd359963bcad7759a334a448757bab0.webp': '273d6ff5e58cc5d0f9b72042a20f8b665bd359963bcad7759a334a448757bab0',
    # Visually reviewed final .14.1 display copies; exact metadata-free bytes.
    'docs/gallery/media/f76ca3d8c86a9cc69f2f774084aad7b72729009bc3f29632687ea644f2149ab2.webp': 'f76ca3d8c86a9cc69f2f774084aad7b72729009bc3f29632687ea644f2149ab2',
    'docs/gallery/media/6aebe218c788d9962ca334a415f7eab69b4973b737150bad74e85b334dd4d9fe.webp': '6aebe218c788d9962ca334a415f7eab69b4973b737150bad74e85b334dd4d9fe',

    # Reviewed consolidated .14.1 palm display copy; exact metadata-free bytes.
    'docs/gallery/media/99630cf95b902647f3b22e039fffe3a517408f52e81a6631c627b902fe8f0ff9.webp': '99630cf95b902647f3b22e039fffe3a517408f52e81a6631c627b902fe8f0ff9',
    # Visually reviewed .14.1 carried-wife Bevy display copy, no metadata.
    'docs/gallery/media/a36686977bdd39ad7166fad9c71438c77b2b577a30ae9be98b2ae652152fc3b3.webp': 'a36686977bdd39ad7166fad9c71438c77b2b577a30ae9be98b2ae652152fc3b3',
    # Reviewed .14.1 Bevy display copies; exact metadata-free WebP bytes.
    'docs/gallery/media/1b3e91259cc71b4003e2c1b06a0509d5a133464c0dc5d3a224614cc22153e91f.webp': '1b3e91259cc71b4003e2c1b06a0509d5a133464c0dc5d3a224614cc22153e91f',
    'docs/gallery/media/89aaaa03ed85db7c12d79d86359bdda7923ca127b826308d538e1e53dc6e783a.webp': '89aaaa03ed85db7c12d79d86359bdda7923ca127b826308d538e1e53dc6e783a',

    # Concurrent .13.2 display copies pinned by the manifest at eafa3e4.
    # Visually reviewed VP8-only images; exact hashes, without embedded metadata.
    'docs/gallery/media/06cf7a33aca7f6605075996727045686d1a03931c3643177e08329adc5633464.webp':
        '06cf7a33aca7f6605075996727045686d1a03931c3643177e08329adc5633464',
    'docs/gallery/media/53d6fc48475f3b3770d82c43232dce7fa8f60b7e2233536e1b55fba50cbd55be.webp':
        '53d6fc48475f3b3770d82c43232dce7fa8f60b7e2233536e1b55fba50cbd55be',
    'docs/gallery/media/cf69f85e72326b3a0f05140bea912776df93d9e607b05f77e75288e988782a29.webp':
        'cf69f85e72326b3a0f05140bea912776df93d9e607b05f77e75288e988782a29',
    # Concurrent .13.1 Bevy display copies pinned by the reviewed manifest.
    # VP8-only, visually reviewed; no research inputs or metadata imported.
    'docs/gallery/media/4607b6cb426cc6c9f043f34a434a009f1680be56e8abaf427d262b5a08591455.webp':
        '4607b6cb426cc6c9f043f34a434a009f1680be56e8abaf427d262b5a08591455',
    'docs/gallery/media/9b97a6efb4a94e05cd5a191f930797e6def06291fcbc9141c11875681efdd42b.webp':
        '9b97a6efb4a94e05cd5a191f930797e6def06291fcbc9141c11875681efdd42b',
    'docs/gallery/media/d26e82e1c36918d3b5090e1a95b09da82f6a7b9f1fc7481d8c6048c35d2dc7f5.webp':
        'd26e82e1c36918d3b5090e1a95b09da82f6a7b9f1fc7481d8c6048c35d2dc7f5',
    # Exact Bevy display copies pinned by the integration manifest at 863fa88.
    # Reviewed visually and as VP8-only files with no embedded metadata. Retain
    # all-reference audit coverage without importing that lane's publication.
    'docs/gallery/media/2e78aa81e7e9cabbabbc86bb4fe412e70bc93e8be8f95d5a3f3da657fb5fbd07.webp':
        '2e78aa81e7e9cabbabbc86bb4fe412e70bc93e8be8f95d5a3f3da657fb5fbd07',
    'docs/gallery/media/65f1882d19ebace68ff15cdf582f67348c07eb1e2964c08aead98a7f03cfb406.webp':
        '65f1882d19ebace68ff15cdf582f67348c07eb1e2964c08aead98a7f03cfb406',
    'docs/gallery/media/0c974350a8c2e0089bd48ed425923f96febe559fafcd8599d01223b0311385e4.webp':
        '0c974350a8c2e0089bd48ed425923f96febe559fafcd8599d01223b0311385e4',
    # Exact Bevy display copies pinned by the integration manifest at 078c8eb.
    # Reviewed visually and as VP8-only files with no embedded metadata. Keep
    # their already-reachable history auditable without importing that lane's
    # gallery/download update. Changed bytes or another path remain refused.
    'docs/gallery/media/82aeb77fb01574d9baac585fa0ad3b4c533afcdd91e40bb445913fe42fae8bfb.webp':
        '82aeb77fb01574d9baac585fa0ad3b4c533afcdd91e40bb445913fe42fae8bfb',
    'docs/gallery/media/8da5780cdb6c29fc0298c8328aa2e8a392d025e5075db41351d9b2c3b1540cf9.webp':
        '8da5780cdb6c29fc0298c8328aa2e8a392d025e5075db41351d9b2c3b1540cf9',
    # Concurrent Bevy display copies pinned by the manifest at d03b4eb.
    # Reviewed visually and as VP8-only files, with no embedded metadata.
    # Preserve the integration lane's work without importing its publication.
    'docs/gallery/media/555c1f8e593741a5903b3af5eeadd23c187d5281945e24460af4219e485b2c63.webp':
        '555c1f8e593741a5903b3af5eeadd23c187d5281945e24460af4219e485b2c63',
    'docs/gallery/media/abb79713e439250d582f4c4994d9638d51eaea633d83bfa5ea31b78d10470425.webp':
        'abb79713e439250d582f4c4994d9638d51eaea633d83bfa5ea31b78d10470425',
    'docs/gallery/media/d4710d638d15205eda7b2d3997b22dd25a93c228b1e88970cddc7cbc91ec7fbc.webp':
        'd4710d638d15205eda7b2d3997b22dd25a93c228b1e88970cddc7cbc91ec7fbc',
}
# Reviewed Ripper common-retirement navigation prose; no corpus export.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('efe9c66cabd03f388efc4578ca474a6b83fcf7f55008c833c643e323ecbacf1b')

# Reviewed concurrent navigation-only prose revisions; other checks retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('d09f529b98909cc014ac10a840013a923e085a0fa833a90f9d526cab5b5dd886')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('645283bd0022de502e3cdb62dce3acceb0815217e9727dd77deccff222100647')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('2717e01bfc6836f1b0315c730e07d4250c2c90c687d880e3a4affbec3d0b6efe')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('7ed0000590cb225d3e9622c3f7f81dc9a9171e83bcee5edef88b0b250f6c62f5')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('696f923c99440c9ab08cad869fefd54de4814a28c931c274867f37576547cf89')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('51530a263a66b2e0229ac80b7f17e4c032b568213f76d74a9fa4f1f2502c730c')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('cb6657ca2d42847f94211674103bc2e9bf9481d758c162c09a2e2f5f51b27ceb')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('28e3604c59fd21b71869b23fe031e5e1d67366b987d05618776f8d3cd35eed36')

# Exact concurrent Bevy swimming display copies, visually reviewed. No corpus
# exports or general binary exception; these remain on their existing refs.
for _reviewed_swim_image in (
    '2fb714a013e93abcb86a9622255953d3ae80c10f733c7e27aa6545cbff9ee0b9',
    '6a7ca3811edf80676af5cd1952f961366acf6f36590bea86d61e2ccbb4980da5',
    'c89e623061dc6043e16e9a905259d1e0ade4d6526a09cba00cc8c7ebead84281',
    'd991de9cd84669c464087258c443a7a50df107c040f42a3152d047acb44b7f53',
    '4f615f83e26d35e4fd4dbe160c8c507074c90ca3b511d0df1db1c018f122c147',
    'cbf6a0d8776a917ff5d5c3f69ac0e5fdaaa95e91e23954def249889be4936702',
    'd3e54626350b45e1b426b59853668e4752f66fda25ad3a3ec87f326ea1feb55c',
):
    REVIEWED_HISTORICAL_IMAGES[f'docs/gallery/media/{_reviewed_swim_image}.webp'] = _reviewed_swim_image


# Preserve the Delphi lane's separately reviewed exact history pins.
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).update({'b1cf7dd58bd4d1d6d31be444cfbafda52e223190d8c7a714cdbccb9f241ec29b', 'e0d73ccc8512488d1eeeeeffe59f904e564311390802c1f8cbb3f99652671038', 'db7592a7124624fc87f2c18ab1f8bc42c75cbf24af68d6fb7a156d3e65d3d099', '116cce10c8c5b59747b9427c9ade76d2134dad68f328fbe6352ce8f08f97f27f', 'c455697540f6899ba94bb4ed5660a37f905cfcb4b0b1b59472cff964f3c1729a'})
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/e26b1917b0f02308d518b0407c07d27be43ef172908ae13725c7dc9ae5b53f50.webp'] = 'e26b1917b0f02308d518b0407c07d27be43ef172908ae13725c7dc9ae5b53f50'

# Reviewed combined Delphi/main navigation prose; exact document only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("3d9a46639e6fc0f77501d669a006ed6f54558db7ae68a388b4717c8a737c2f24")
# Reviewed minimal mission alpha adapter link; existing unknown routes retained.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("2717e01bfc6836f1b0315c730e07d4250c2c90c687d880e3a4affbec3d0b6efe")
# Reviewed detached source activation link, retaining unknown attribution/cadence.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("645283bd0022de502e3cdb62dce3acceb0815217e9727dd77deccff222100647")
# Reviewed concurrent Kabuto navigation variants: two source-link lines only,
# with the existing unknown attribution scope and no corpus or ABI additions.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].update({
    "4d60d2742be90e72f0c6fa4f139f5141330f6e9bbc78061d1afcb019ab2d0185",
    "8ece7fa3cfca859b9ea9d542d9d1a9c040ff60b4adf428f66a7bc7ad737f3998",
})
# Reviewed concurrent Ripper query links and existing failure navigation prose;
# attribution remains unknown, without corpus, ABI or ordinary-play claims.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("192ec1b8302dedf7a3578474cdbab8cc439ef9bafa4bea5b1589d1bfd084204c")

# Reviewed owned Delphi consumer link; existing aliases/statuses retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f223a1d2e2b3f2b2d26f26d182e9868353f18d29e6d03d8185dd3b51b2ed88fc')
# Reviewed exact mission-method revision against its reviewed parent: explicit
# pose/platform-provider scope and unknown routes, without corpus or raw inputs.
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).add('c2b89f177329f79ba9618ead45c59ddfc54fcf60047f8a3844fe53bdd9e276db')


# Exact concurrent minimal revisions reviewed against already pinned source/docs.
# Mission owner code and navigation/scope prose only; no corpus or ABI export.
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-game/src/mission_objectives.rs', set()).add(
    '44332c482aeb4c0b7a2c5f424880042be709f7949e5b07f7574bf0a4e5ad4553')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '2f8e95c41d6c7ce9cb7e88d24ed1e1e09a3588ca4529fd9a980ec898277dedcd')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).update({
    '11c9d5b7d58d4c9df2679cbed1cf714d6e51ee2bc4da0d02e7c88121948c8b51',
    '8b7be2b646f18d5990b9537d22e9a9a05bafb3379bb3d5dc3089f7d8e019e02a',
    '6564be74147e84c1acf67c5364b5061b9a1b7fde68350a6581f5a721161cc109',
})
# Concurrent Kabuto Bevy display copies pinned by the manifest at 0a60d88;
# visually reviewed and VP8-only, without embedded metadata or corpus inputs.
for _reviewed_kabuto_image in (
    '1fedd631ad9ad9ce7f30c257c620c08afcdc958cb70c13d27be38841d75d604a',
    '54a9846cbe37c5331b8366631766009131c17e6c6341d62ef04d11108abc108e',
    'b0fd482362e840ba9003e7a24c28b19fc29946bae18ce2c1544034ea9a15c80a',
):
    REVIEWED_HISTORICAL_IMAGES[f'docs/gallery/media/{_reviewed_kabuto_image}.webp'] = _reviewed_kabuto_image


# Exact concurrent minimal navigation/mission-scope revisions, reviewed against
# their already pinned parents. Unknown routes stay unknown; no corpus/ABI data.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '64d753ba53466fdb363d6aa7d4f4149be21fb5874e4deca99ce88a9113811d18',
    '3f2cef0bb5e3aa34732c4b79597a9607dbf7b9742c137c2a3e65866cbc34f25e',
})
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    'b094f6965b7f60396b62cabdea493af297c88a043dc9abaa97207bd0ad24762a',
    'b26fc444c044f18cad825828245f6dd9b70834f2893ecda6bedb3e055de7e7d6',
})
# Exact concurrent navigation prose and the handwritten mode70 continuation.
# No listing export or broader decompiler-label exemption.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '0c63059b6579e15d4d9a265d1a74958164aacbae8ac373f41b7344ea6f783a4c',
    '82f09231496d1471e46b03eb2530eb456b1fbae6e1ae60868b294726ab2771c2',
    '051db3423d62e0b494ba39e7aa53840adef7473310c30cc6ca967448b26ffc04',
    '8df60652cf9bb472d9053e4dceb1898575818848bf273ab172fc4eae8c8cacd2',
    'a3ca9815ba2b343503f6d9963653f11b66a1ca8566b380ce1cddff963c765533',
})
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('cde5afc3277c7b48e0295f540b5e1690a4cf81c7e9e54e107d33f478bea25699')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('b7d4012cc2d7d0223de1652ab291f206a37633f8de447cb2b1d9ee7a3e764a77')
REVIEWED_ATTRIBUTION_LABELS['crates/giants-game/src/ripper_primary_turn.rs'].add('f5686c820cffe2a42ab833bb9de5e45db8dbc0fe3fc4c220fa0b39deaa3d8347')
# Concurrent Bevy Delphi display copies pinned by manifest31c48c5; visually
# reviewed, VP8-only and without embedded metadata. Other checks remain active.
REVIEWED_HISTORICAL_IMAGES.update({
    # Exact additional Bevy display copy pinned by manifest4fd0fa2; VP8-only,
    # visually reviewed with no embedded metadata or broader binary exception.
    'docs/gallery/media/ad9f32386ac3f018c9a3cd9714a9a38c67acc577c57ccfafe29c68db79614c74.webp':
        'ad9f32386ac3f018c9a3cd9714a9a38c67acc577c57ccfafe29c68db79614c74',
    'docs/gallery/media/1e66bd066a570559184d3c3d46044f8482aa12baf5948ed7d0a291aa2e491f0f.webp':
        '1e66bd066a570559184d3c3d46044f8482aa12baf5948ed7d0a291aa2e491f0f',
    'docs/gallery/media/ad2acad3728feaf31727d8897a9b00008d03a4a0cab43273f34b83fa9a54db97.webp':
        'ad2acad3728feaf31727d8897a9b00008d03a4a0cab43273f34b83fa9a54db97',
    'docs/gallery/media/e5af7de93aa608ac6d08a840cbaba31699f30d9b9afca916f5e64c6ae66bc80a.webp':
        'e5af7de93aa608ac6d08a840cbaba31699f30d9b9afca916f5e64c6ae66bc80a',
})

# Exact reviewed concurrent handwritten mission predicates and navigation prose.
# These digest/path pins do not authorize native listings or broader patterns.
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-game/src/mission_objectives.rs', set()).add('d8353c591b3bde4e56762137e076e81e2f03e1fb955c592341861d895771bcba')
# The canonical Ripper/current callbackless-owner admission changes retain the
# already reviewed predicate aliases; no new native listing or attribution.
REVIEWED_ATTRIBUTION_LABELS['crates/giants-game/src/mission_objectives.rs'].add('44332c482aeb4c0b7a2c5f424880042be709f7949e5b07f7574bf0a4e5ad4553')
# The current-owner method paragraph retains the reviewed mission aliases.
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).add('df7faebabecca47a7ca3deae03da0c4d8d1015981984603a1112814f293c098b')
# Exact public concurrent method/receipt prose: existing aliases are unchanged;
# only handwritten dependency, provider and bounded encounter reports were added.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    '8b7be2b646f18d5990b9537d22e9a9a05bafb3379bb3d5dc3089f7d8e019e02a',
    '6564be74147e84c1acf67c5364b5061b9a1b7fde68350a6581f5a721161cc109',
})
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).add('afe08bdafc0cd1d53d02678ac7966039bddecef9df6d893136a5521e4e08f18c')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).add('6ac97ba04dd0ea6e7da65e6b400d18694dce3df4108d547cc8c2fb5735b72c67')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).add('28a8dc6d6286c7f0519f35b5b9454eedb338ffc1f1484b61000e3bcca3d927db')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).add('70fa82a4652d958acd47ceb239829770c1e95a06ac8b894db48d5089d988f498')

# Reviewed merge of the same minimal mission-death navigation prose.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('b950e4f5955f11349c3dab304117716ca766230e9af71db53114884f88701a17')

# Reviewed exact concurrent navigation/method prose; no new listing allowance.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('6c9e7ea26cb2735e1d3f273576e25293fd59c87b17bf55fc3626b1ea97782793')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('c97c0a11b8a46d397caf1e3a452bc9659086e82e419160ba398ad3ab717bfc37')
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('451d56ef6c767dea3e2f7c6be8f6bb73b80a8130d60b5b627359a21a8fa7f5e4')


# Reviewed exact concurrent Delphi navigation and mission-provider prose.
# No additional path or pattern exemption is introduced.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f223a1d2e2b3f2b2d26f26d182e9868353f18d29e6d03d8185dd3b51b2ed88fc')
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('c2b89f177329f79ba9618ead45c59ddfc54fcf60047f8a3844fe53bdd9e276db')

# Reviewed exact concurrent Kabuto navigation merge; aliases remain minimal.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('6d506967455af6c6aa18626584b075efbe1831985cf84cffda296f2e95363f47')

# Reviewed exact mission-method merge of the existing provider and NPC prose.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('5dc94851cc034fc9c4865af25ccbc15cfb8e7b86d306729d0e36231476425853')


def approved_images(root):
    """Exact display copies authorized by the owner; no general binary exception."""
    manifest = Path(root)/'docs/gallery/manifest.json'
    if not manifest.exists():
        return dict(REVIEWED_HISTORICAL_IMAGES)
    images = json.loads(manifest.read_text(encoding='utf8')).get('images', {})
    return dict(REVIEWED_HISTORICAL_IMAGES) | {
        'docs/gallery/'+name: digest for name, digest in images.items()
        if re.fullmatch(r'media/[a-f0-9]{64}\.webp', name)
        and Path(name).stem == digest}


# Reviewed minimal swim-turbo navigation; uncertain name and source links only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("d09f529b98909cc014ac10a840013a923e085a0fa833a90f9d526cab5b5dd886")

# Reviewed concurrent Kabuto idle-continuation source link; existing unknown
# attribution scope retained, without corpus or ABI additions.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("b7d4012cc2d7d0223de1652ab291f206a37633f8de447cb2b1d9ee7a3e764a77")

# Reviewed minimal swim-reset source link; existing unknown attribution scope.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("8df60652cf9bb472d9053e4dceb1898575818848bf273ab172fc4eae8c8cacd2")

# Reviewed concurrent Kabuto foot-contact source/diagnostic links; explicitly
# unknown correspondence and CPU scope, without corpus or ABI additions.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("a3ca9815ba2b343503f6d9963653f11b66a1ca8566b380ce1cddff963c765533")
# Reviewed concurrent contact-impact source links and explicit limits; the parent
# document is already pinned above. No corpus, ABI or new attribution is added.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("82f09231496d1471e46b03eb2530eb456b1fbae6e1ae60868b294726ab2771c2")
# Reviewed concurrent Ripper held-adapter links against its approved parent:
# unknown naming routes and explicit runtime/fidelity limits, without corpus.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("cde5afc3277c7b48e0295f540b5e1690a4cf81c7e9e54e107d33f478bea25699")
# Reviewed concurrent mission-death navigation: one retained PC alias in a
# Rustdoc header, curated attribution summaries and receipt-bound diagnostic
# limits. No corpus/listing, original payload or general label exception.
REVIEWED_ATTRIBUTION_LABELS.setdefault("crates/giants-game/src/mission_objectives.rs", set()).add(
    "d8353c591b3bde4e56762137e076e81e2f03e1fb955c592341861d895771bcba")
REVIEWED_ATTRIBUTION_LABELS.setdefault("docs/MISSION_PROGRESSION.md", set()).update({
    "451d56ef6c767dea3e2f7c6be8f6bb73b80a8130d60b5b627359a21a8fa7f5e4",
    "afe08bdafc0cd1d53d02678ac7966039bddecef9df6d893136a5521e4e08f18c",
    "28a8dc6d6286c7f0519f35b5b9454eedb338ffc1f1484b61000e3bcca3d927db"})
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].update({
    "b950e4f5955f11349c3dab304117716ca766230e9af71db53114884f88701a17",
    "6c9e7ea26cb2735e1d3f273576e25293fd59c87b17bf55fc3626b1ea97782793",
    "6ac97ba04dd0ea6e7da65e6b400d18694dce3df4108d547cc8c2fb5735b72c67"})

# Reviewed minimal navigation/death-objective summaries in concurrent reachable
# history. Exact Git blobs and sole paths; no extraction or corpus approval.
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/MISSION_PROGRESSION.md', set()).add(
    '5dc94851cc034fc9c4865af25ccbc15cfb8e7b86d306729d0e36231476425853')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).update({
    '8b5d7cb93ceadf1196ab93e4e191e380ca405539cb5b0aabccdd65e31aef3db6',
    '6d506967455af6c6aa18626584b075efbe1831985cf84cffda296f2e95363f47',
    '1c76ee3041990643a88eac71c00ef1ed603a50878f060e91b6f5fa41fbe51bfc'})

# Reviewed minimal Delphi display navigation; exact blob/path only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("db32f55bc58b482c0b7f1eb0c10248120667becb0c09653e9f8b86ccfa43862b")

# Reviewed concurrent mission/navigation summaries: existing bounded aliases,
# explicit unknown/probable attributions; no new listing, corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    '3d2883f7ea1ca6d15f3600be677d317c2d7032a0a0732f74fbbe74cf90b0ba6e',
    '7cc30150054c7b0aaf6099b285ca28f13129ccf000032191e722663a01283606',
    '80e06a7a9c3314acc00a01abf06bc60b39afbbd5bff1058f95265d88b745b734',
})
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'e4b487aeac80461f60389159b981b43c7b7e5777b30af6731d27154041ae3631',
})

# Reviewed concurrent display copies, visually inspected and pinned by main
# gallery manifest. Exact VP8-only WebP bytes without embedded metadata.
REVIEWED_HISTORICAL_IMAGES.update({
    'docs/gallery/media/85a256b6bb24874ec00521575221e757a416cac091df10bff194dcd323ecaa64.webp': '85a256b6bb24874ec00521575221e757a416cac091df10bff194dcd323ecaa64',
    'docs/gallery/media/a0a4bda0e21748cb351a72ecfdf981c61acbbc1a176bc3372b5209fb5f4cd942.webp': 'a0a4bda0e21748cb351a72ecfdf981c61acbbc1a176bc3372b5209fb5f4cd942',
    'docs/gallery/media/a7332dc5f59f75d06f2c65014d789f7459436ae510aa19e5132fe0bff90ab81b.webp': 'a7332dc5f59f75d06f2c65014d789f7459436ae510aa19e5132fe0bff90ab81b',
    'docs/gallery/media/d3fda69a080d2528723b341d93f9c765bc1ac85311d0850bceed1fced955d8cb.webp': 'd3fda69a080d2528723b341d93f9c765bc1ac85311d0850bceed1fced955d8cb',
})

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("fbb49d51abb611a3ecb587075dfa1a879e0c99bdcd535b276d278de63028d27c")

# Reviewed minimal normal-view/item navigation; exact blob/path only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("bdbd4921faa0a8b550b2e9dde4549a5fa241dd08619aac4a2e1ae6f2517907db")

# Reviewed concurrent Kabuto navigation summary: existing bounded aliases,
# explicit unknown/probable attributions; no new listing, corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'f29791931c1203c10e36f3aa779494159c90bdb5696adcaf9ebfbdf2752c24af',
})

# Reviewed concurrent display copies, visually inspected and pinned by main
# gallery manifest. Exact VP8-only WebP bytes without embedded metadata.
REVIEWED_HISTORICAL_IMAGES.update({
    'docs/gallery/media/35a51080b2ac34d2dc549a3f0ab4f7cb6a2796092e90c89cae39d4afbe7aa4fa.webp': '35a51080b2ac34d2dc549a3f0ab4f7cb6a2796092e90c89cae39d4afbe7aa4fa',
    'docs/gallery/media/f6f6273f3cdc05ea6284de44a25805e9927d839af864c5e6c87932927fbb97dd.webp': 'f6f6273f3cdc05ea6284de44a25805e9927d839af864c5e6c87932927fbb97dd',
})

# Reviewed minimal owned-readiness navigation; exact Git blob/path only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("97a7dc98781fc79030a98bc64f719e0a22ec03ed535b45794e66ce5a4ca549e9")

# Reviewed concurrent bounded Kabuto predicate navigation, unknown attribution;
# no new corpus/ABI data. Exact document bytes and sole path only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("181a9aa2870aa85291d54a6e1d30beeb541a6176a42b52ae81027789d748efed")


# Reviewed bounded no-target caller source link on the existing unknown route;
# no new attribution, ABI or raw corpus. Exact normalized Git blob only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('8ece7fa3cfca859b9ea9d542d9d1a9c040ff60b4adf428f66a7bc7ad737f3998')


# Reviewed combined current-main navigation and bounded Kabuto source link;
# existing minimal names/statuses retained, no new corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('4d60d2742be90e72f0c6fa4f139f5141330f6e9bbc78061d1afcb019ab2d0185')


# Reviewed public concurrent navigation revisions: qualified Delphi water,
# detached-context and mission-failure source routes only. Existing identity
# statuses and no-ABI/no-corpus limits are retained; exact sole-path bytes.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '645283bd0022de502e3cdb62dce3acceb0815217e9727dd77deccff222100647',
    '7ed0000590cb225d3e9622c3f7f81dc9a9171e83bcee5edef88b0b250f6c62f5',
    '2717e01bfc6836f1b0315c730e07d4250c2c90c687d880e3a4affbec3d0b6efe',
})
# Public concurrent Delphi Bevy display copies, pinned by the manifest at
# f208027. Visually reviewed VP8-only files without embedded metadata. Keep
# their historical refs auditable without importing their gallery or runtime.
for _reviewed_delphi_contact_image in (
    '4f615f83e26d35e4fd4dbe160c8c507074c90ca3b511d0df1db1c018f122c147',
    'cbf6a0d8776a917ff5d5c3f69ac0e5fdaaa95e91e23954def249889be4936702',
):
    REVIEWED_HISTORICAL_IMAGES[f'docs/gallery/media/{_reviewed_delphi_contact_image}.webp'] = _reviewed_delphi_contact_image


# Reviewed combined main navigation and bounded foot-contact source links.
# Existing aliases/statuses retained; no new symbols, attribution, corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'b7d4012cc2d7d0223de1652ab291f206a37633f8de447cb2b1d9ee7a3e764a77',
    'a3ca9815ba2b343503f6d9963653f11b66a1ca8566b380ce1cddff963c765533',
})


# Reviewed concurrent Delphi source navigation and public Bevy display copies.
# Manifest31c48c5 pins all three VP8-only images; no metadata or corpus imported.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('d09f529b98909cc014ac10a840013a923e085a0fa833a90f9d526cab5b5dd886')
for _reviewed_delphi_boost_image in (
    '1e66bd066a570559184d3c3d46044f8482aa12baf5948ed7d0a291aa2e491f0f',
    'ad2acad3728feaf31727d8897a9b00008d03a4a0cab43273f34b83fa9a54db97',
    'e5af7de93aa608ac6d08a840cbaba31699f30d9b9afca916f5e64c6ae66bc80a',
):
    REVIEWED_HISTORICAL_IMAGES[f'docs/gallery/media/{_reviewed_delphi_boost_image}.webp'] = _reviewed_delphi_boost_image


# Reviewed bounded Kabuto impact-birth source link and explicit world limits.
# Existing aliases/statuses retained; no new symbols, attribution, corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('82f09231496d1471e46b03eb2530eb456b1fbae6e1ae60868b294726ab2771c2')


# Reviewed concurrent Delphi unknown source routes and public Bevy shore copy.
# Exact minimal documents and manifest4fd0fa29 VP8-only display image.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '8df60652cf9bb472d9053e4dceb1898575818848bf273ab172fc4eae8c8cacd2',
    '0c63059b6579e15d4d9a265d1a74958164aacbae8ac373f41b7344ea6f783a4c',
})
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/ad9f32386ac3f018c9a3cd9714a9a38c67acc577c57ccfafe29c68db79614c74.webp'] = 'ad9f32386ac3f018c9a3cd9714a9a38c67acc577c57ccfafe29c68db79614c74'


# Exact merge union of the reviewed Kabuto and main navigation summaries.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '6c9e7ea26cb2735e1d3f273576e25293fd59c87b17bf55fc3626b1ea97782793'
)

# Exact concurrent Delphi selector navigation; attribution remains unknown.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    'c97c0a11b8a46d397caf1e3a452bc9659086e82e419160ba398ad3ab717bfc37'
)

# Exact public navigation and mission-entry revisions reviewed after concurrent
# publication. Probable/unknown identities and failed acceptance remain explicit;
# this permits only these document blobs, not extracted research or other paths.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '8b5d7cb93ceadf1196ab93e4e191e380ca405539cb5b0aabccdd65e31aef3db6',
    'f223a1d2e2b3f2b2d26f26d182e9868353f18d29e6d03d8185dd3b51b2ed88fc',
})
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    '451d56ef6c767dea3e2f7c6be8f6bb73b80a8130d60b5b627359a21a8fa7f5e4',
    'c2b89f177329f79ba9618ead45c59ddfc54fcf60047f8a3844fe53bdd9e276db',
})
# Exact public PR merge union of those summaries and existing Kabuto navigation.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '6d506967455af6c6aa18626584b075efbe1831985cf84cffda296f2e95363f47'
)
# Reviewed concurrent public mission/source revisions. The retained PC aliases
# remain bounded navigation comments, with probable/unknown attribution stated.
# No listing, corpus, new path allowance or relaxed hazard pattern is included.
REVIEWED_ATTRIBUTION_LABELS['crates/giants-game/src/mission_objectives.rs'].add(
    '44332c482aeb4c0b7a2c5f424880042be709f7949e5b07f7574bf0a4e5ad4553'
)
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '1c76ee3041990643a88eac71c00ef1ed603a50878f060e91b6f5fa41fbe51bfc'
)
# Exact merge of that six-line action3 summary with existing Kabuto navigation.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '2f8e95c41d6c7ce9cb7e88d24ed1e1e09a3588ca4529fd9a980ec898277dedcd'
)
# Reviewed jump navigation summary: unknown correspondence, no implementation claim.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '3f2cef0bb5e3aa34732c4b79597a9607dbf7b9742c137c2a3e65866cbc34f25e'
)
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    '8b7be2b646f18d5990b9537d22e9a9a05bafb3379bb3d5dc3089f7d8e019e02a',
    '6564be74147e84c1acf67c5364b5061b9a1b7fde68350a6581f5a721161cc109',
    '5dc94851cc034fc9c4865af25ccbc15cfb8e7b86d306729d0e36231476425853',
    # Concurrent harmonized platform/mission narrative; unchanged bounded alias.
    '11c9d5b7d58d4c9df2679cbed1cf714d6e51ee2bc4da0d02e7c88121948c8b51',
})


# Reviewed bounded jump integration summary; prototype attribution stays unknown.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f29791931c1203c10e36f3aa779494159c90bdb5696adcaf9ebfbdf2752c24af')

# Reviewed concurrent public Delphi display copy at 5dc403d4: exact content hash,
# visually inspected VP8-only WebP, no embedded metadata. Preserve its historical
# auditability without importing another lane's runtime or gallery entries.
REVIEWED_HISTORICAL_IMAGES[
    'docs/gallery/media/0b879091911ded6bb275f76d7e385bd0a20b9341be567f53748f03bc072435fe.webp'
] = '0b879091911ded6bb275f76d7e385bd0a20b9341be567f53748f03bc072435fe'


# Reviewed concurrent public navigation/method summaries: bounded Kabuto jump
# dependencies and Mecc mission ownership, with explicit probable/unknown names.
# The sole added PC alias is a minimal common-death-predicate reference; no
# listing, native input, personal path or broad hazard exemption is included.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'e4b487aeac80461f60389159b981b43c7b7e5777b30af6731d27154041ae3631',
    '64d753ba53466fdb363d6aa7d4f4149be21fb5874e4deca99ce88a9113811d18',
    '3f2cef0bb5e3aa34732c4b79597a9607dbf7b9742c137c2a3e65866cbc34f25e',
})
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({
    'b094f6965b7f60396b62cabdea493af297c88a043dc9abaa97207bd0ad24762a',
    'b26fc444c044f18cad825828245f6dd9b70834f2893ecda6bedb3e055de7e7d6',
})


# Reviewed concurrent Delphi display navigation: unknown attribution, bounded
# producer/consumer prose only; existing minimal aliases and all other checks retained.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'db32f55bc58b482c0b7f1eb0c10248120667becb0c09653e9f8b86ccfa43862b',
    'fbb49d51abb611a3ecb587075dfa1a879e0c99bdcd535b276d278de63028d27c',
})

# Reviewed merge union: existing qualified source routes, no new corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("bca5b72473768d8cb5c6a58b78a963ce30fa85f7287901593c5f29f28704f0ff")

# Reviewed concurrent NPC path prerequisite summary: four minimal PC aliases,
# unknown prototype correspondence and explicit runtime limits; sole exact blob.
REVIEWED_ATTRIBUTION_LABELS.setdefault("docs/OWNED_NPCS.md", set()).add(
    "d353047179e6cffb595a256de0bf18942f02e6cb83e4c867906a5bba89268e23"
)

# Reviewed concurrent Kabuto navigation refinement: existing unknown routes,
# state/category and scalar source links only. Exact sole-path blob.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add(
    "f6d93b77aa5a901b486d8b184c60cab8fb2766a080e3cf8f2d998f0185b7fda6"
)

# Concurrent public Kabuto display copy pinned by manifest e0e2d3d. Visually
# inspected; exact VP8-only WebP without metadata. No other path/data allowance.
REVIEWED_HISTORICAL_IMAGES[
    "docs/gallery/media/4765a84a40bb64bc98bffa47328ef94f7ed4bd2e9010c29eac27adc9ff99b894.webp"
] = "4765a84a40bb64bc98bffa47328ef94f7ed4bd2e9010c29eac27adc9ff99b894"

# Reviewed owned pending source link: unknown attribution, required live producers; sole exact navigation blob.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("c3dfa11a9604495c4efd5f569a40e92f3d9501b1882caef4335aa32036324cac")

# Reviewed concurrent NPC path summaries: unchanged bounded aliases, unknown
# attribution and explicit failed/runtime-unverified receipts. Sole exact path.
REVIEWED_ATTRIBUTION_LABELS["docs/OWNED_NPCS.md"].update({
    "99a048aa836aaba9bb4978c345680d6d4c7ab43cc6a97370042d9de0ca275478",
    "f7cd2205c7003c8ee7f4b2a51172a4ba31d4ed48ccc7b30cafadce34d4483539",
    "9897376f20619b012e8c9597cc76ef8eb0e3b2fa5be197ca7baf7bb9c7f1acd8",
})
# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("b9c32b691cc95ef12ee42b768a179abcb43ab2dbdc3bb8718938e47d7a6c44d1")



# Reviewed bounded target-predicate navigation; attribution remains unknown.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('181a9aa2870aa85291d54a6e1d30beeb541a6176a42b52ae81027789d748efed')

# Reviewed concurrent Delphi viewport/item navigation: ten bounded prose lines,
# unknown attribution, unchanged minimal aliases; exact sole-path pin only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    'bdbd4921faa0a8b550b2e9dde4549a5fa241dd08619aac4a2e1ae6f2517907db'
)
# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("b5e7fde7d0a631a4d7a8ecf3273dc735d3e81dc1943fa481b415ffe2529288d9")

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("458bdf8077d6f6eaee1c1d33ec23bc6f717eba50090479b6f4442bcda92f19d9")

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("866efba509ee6aa4b3a9832e461bab9810e75d0dda9c68cade27436033a08e01")

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("5b94a6362d4afcb231e777ba27eba8b1add1cd1a6e5ad3db3cd5bc9b94cfc8d9")

# Reviewed bounded concurrent NPC/Kabuto summaries and the exact display copy
# pinned by gallery manifest 626549d5. Existing attribution/hazard checks remain.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add(
    '5689eb275e3a231a483bae324a4378011d6e3b253e27f1f3d523798146384628')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    'f83c1d0cf737bd57643ad5c8f9395354fa055c149c587222bd260f451a735b23')
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/56d961f06468bf73598eca139da140b2b493b927836db1ba8b8d4351ec14b728.webp'] = '56d961f06468bf73598eca139da140b2b493b927836db1ba8b8d4351ec14b728'

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("ac560be04f91c164c623b00e475322a5c1887e822fa321934853d2129cafbbdd")

# Reviewed bounded concurrent NPC/shop summaries and the exact Kabuto display
# copy pinned by gallery manifest db189341. No corpus/pattern exemption.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add(
    '1ae79722adaa2c1a15ae7571519ab86366730ed56a0f3b8bb0328aa402223802')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '984d1a7cdca9c3fffc789366c97ba85096d1b1df81f814dcef0a2e3d23700290',
    '4e2fa8826e29a708924d686fe422b2e0c4ce18a1cf1bdb43a196ed8752254f1e',
})
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/36aa118de720d21ee8fd027b844415097910ef2664469bd7ac70a6357f396262.webp'] = '36aa118de720d21ee8fd027b844415097910ef2664469bd7ac70a6357f396262'

# Reviewed minimal Delphi runtime-producer link; exact navigation blob only.
REVIEWED_ATTRIBUTION_LABELS["docs/SYMBOL_NAVIGATION.md"].add("614f926f7de130c8c5ff338f64ee86d12efbc3e82515dd1e8e5d4596fde094bb")

# Reviewed Delphi display copy: exact receipt-bound source render, metadata
# stripped; no corpus or executable allowance. Manifest records its limits.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/a2db5e69bbeb2c59c14d99acfd87adc22acfecfd7b3b536717df377effa6caea.webp'] = 'a2db5e69bbeb2c59c14d99acfd87adc22acfecfd7b3b536717df377effa6caea'


def reachable_paths(root, approved):
    # A subtree reused at the same prefix has exactly the same historical paths.
    # Keep the prefix in the key: a reviewed image/alias at a different path must
    # still be inspected. Submodules stay leaves, as with recursive ls-tree.
    rows = subprocess.check_output([
        'git', '-C', str(root), 'log', '--all', '--no-show-signature',
        '--no-notes', '--format=%H %T',
    ]).decode().splitlines()
    commits = [row.split()[0] for row in rows]
    pending = [('', row.split()[1]) for row in rows]
    seen = set()
    blobs, restricted = {}, set()
    with subprocess.Popen(['git', '-C', str(root), 'cat-file', '--batch'],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as reader:
        while pending:
            prefix, identity = pending.pop()
            if (prefix, identity) in seen:
                continue
            seen.add((prefix, identity))
            reader.stdin.write((identity+'\n').encode())
            reader.stdin.flush()
            header = reader.stdout.readline().decode().split()
            if len(header) != 3 or header[:2] != [identity, 'tree']:
                raise ValueError('Git tree response differs from requested object')
            size = int(header[2])
            data = reader.stdout.read(size)
            if len(data) != size or reader.stdout.read(1) != b'\n':
                raise ValueError('Truncated Git tree response')
            hash_size = len(identity) // 2
            if hash_size not in (20, 32):
                raise ValueError('Unsupported Git object identity length')
            at = 0
            while at < size:
                space = data.index(b' ', at)
                end = data.index(b'\0', space)
                mode = int(data[at:space], 8)
                path = prefix + data[space+1:end].decode('utf8')
                child_end = end + 1 + hash_size
                if child_end > size:
                    raise ValueError('Truncated Git tree entry')
                child = data[end+1:child_end].hex()
                at = child_end
                if mode == 0o40000:
                    pending.append((path+'/', child))
                    continue
                if (Path(path).suffix.lower() in RESTRICTED and path not in approved) or mode in (0o120000, 0o160000):
                    restricted.add(path)
                if mode != 0o160000:
                    blobs.setdefault(child, set()).add(path)
        reader.stdin.close()
        if reader.wait() != 0:
            raise ValueError('Git tree reader failed')
    return commits, blobs, restricted


# Reviewed shop navigation adds three literal prototype search routes, all
# unknown. Existing minimal PC aliases remain unchanged; exact path/blob only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '2a50f87937909339320be261eb47c03215d73a8cee9fd141ccb441fa5fe264da'
)


# Reviewed additional unknown prototype route for bounded machinegun spread;
# existing minimal aliases unchanged, no native listings or corpus published.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '668b1eb9338f03aeebfc3e00feee3f9eae3cb3af047f39d1259074106a81c50c'
)


def scan(root):
    approved = approved_images(root)
    def git(*args):
        return subprocess.check_output(['git', '-C', str(root), *args])

    commits, blobs, restricted = reachable_paths(root, approved)
    findings = [dict(path=p, flags=['restricted_path_or_link']) for p in sorted(restricted)]
    with subprocess.Popen(['git', '-C', str(root), 'cat-file', '--batch'],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as reader:
        for identity, paths in blobs.items():
            path = sorted(paths)[0]
            reader.stdin.write((identity+'\n').encode())
            reader.stdin.flush()
            header = reader.stdout.readline().decode().split()
            data = reader.stdout.read(int(header[2]))
            reader.stdout.read(1)
            digest = hashlib.sha256(data).hexdigest()
            reviewed_labels = all(digest in REVIEWED_ATTRIBUTION_LABELS.get(p, ())
                                  for p in paths)
            flags = [name for name, pattern in PATTERNS.items()
                     if pattern.search(data)
                     and not (name == 'decompiler_label' and reviewed_labels)]
            approved_image = (all(p in approved for p in paths)
                              and all(hashlib.sha256(data).hexdigest() == approved[p] for p in paths)
                              and data.startswith(b'RIFF') and data[8:12] == b'WEBP')
            if any(p in approved for p in paths) and not approved_image:
                flags.append('approved_image_hash_or_format_mismatch')
            if b'\0' in data and not approved_image:
                flags.append('binary_nul')
            if flags:
                findings.append(dict(path=path, blob=identity, flags=flags))
        reader.stdin.close()
        reader.wait()
    return dict(head=git('rev-parse', 'HEAD').decode().strip(),
                reachable_commits=len(commits), unique_blobs_scanned=len(blobs),
                findings=findings,
                limitations='Selected patterns only; no protected-expression comparison or legal clearance.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    report = scan(Path(__file__).resolve().parents[1])
    with args.output.open('x', encoding='utf8') as output:
        json.dump(report, output, indent=2)
        output.write('\n')
    print(json.dumps({k: report[k] for k in ('head', 'reachable_commits', 'unique_blobs_scanned')}
                     | dict(findings=len(report['findings']))))
    if report['findings']:
        raise SystemExit(1)



# Reviewed concurrent mission prose/source revision: existing probable death alias,
# no new native listing, signature, corpus or attribution status. Exact path/blob.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('6564be74147e84c1acf67c5364b5061b9a1b7fde68350a6581f5a721161cc109')

# Reviewed concurrent mission prose/source revision: existing probable death alias,
# no new native listing, signature, corpus or attribution status. Exact path/blob.
REVIEWED_ATTRIBUTION_LABELS['crates/giants-game/src/mission_objectives.rs'].add('44332c482aeb4c0b7a2c5f424880042be709f7949e5b07f7574bf0a4e5ad4553')

# Reviewed local milestone summary: existing probable alias, no new corpus.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('8b7be2b646f18d5990b9537d22e9a9a05bafb3379bb3d5dc3089f7d8e019e02a')

# Reviewed query-dependency integration: unchanged probable death alias only.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('11c9d5b7d58d4c9df2679cbed1cf714d6e51ee2bc4da0d02e7c88121948c8b51')

# Reviewed concurrent Kabuto navigation: existing aliases and unknown statuses.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('2f8e95c41d6c7ce9cb7e88d24ed1e1e09a3588ca4529fd9a980ec898277dedcd')
# Display pair pinned by 797be3d: visually inspected, exact SHA256 and VP8-only
# chunks. Retained loading/partial banner and caption's diagnostic limitations.
REVIEWED_HISTORICAL_IMAGES.update({
    'docs/gallery/media/54a9846cbe37c5331b8366631766009131c17e6c6341d62ef04d11108abc108e.webp': '54a9846cbe37c5331b8366631766009131c17e6c6341d62ef04d11108abc108e',
    'docs/gallery/media/b0fd482362e840ba9003e7a24c28b19fc29946bae18ce2c1544034ea9a15c80a.webp': 'b0fd482362e840ba9003e7a24c28b19fc29946bae18ce2c1544034ea9a15c80a',
})

# Reviewed merged/corrected objective-owner method: unchanged minimal alias and
# attribution statuses; no new native listing, ABI or corpus.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].update({'b26fc444c044f18cad825828245f6dd9b70834f2893ecda6bedb3e055de7e7d6', 'b094f6965b7f60396b62cabdea493af297c88a043dc9abaa97207bd0ad24762a'})
# Exact VP8-only Delphi display copy at 5dc403d, inspected with its caption.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/0b879091911ded6bb275f76d7e385bd0a20b9341be567f53748f03bc072435fe.webp'] = '0b879091911ded6bb275f76d7e385bd0a20b9341be567f53748f03bc072435fe'

# Reviewed concurrent Kabuto jump boundary: existing aliases, unknown route,
# no implemented-jump, ABI or native initialization claim. Exact blob only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('3f2cef0bb5e3aa34732c4b79597a9607dbf7b9742c137c2a3e65866cbc34f25e')

# Reviewed CI merge/concurrent navigation prose: existing minimal aliases,
# separately scoped action2 owner and still-unknown jump route; no new ABI,
# complete jump or native initialization claim. Exact paths/blobs only.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('7cc30150054c7b0aaf6099b285ca28f13129ccf000032191e722663a01283606')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('64d753ba53466fdb363d6aa7d4f4149be21fb5874e4deca99ce88a9113811d18')


# Reviewed receipt-bound Mecc mission summary: same minimal probable alias,
# no new corpus, ABI/layout or confirmed-attribution claim. Exact bytes only.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('3d2883f7ea1ca6d15f3600be677d317c2d7032a0a0732f74fbbe74cf90b0ba6e')
# Three visually inspected same-build Bevy display copies; VP8-only, no metadata.
REVIEWED_HISTORICAL_IMAGES.update({
    'docs/gallery/media/a0a4bda0e21748cb351a72ecfdf981c61acbbc1a176bc3372b5209fb5f4cd942.webp': 'a0a4bda0e21748cb351a72ecfdf981c61acbbc1a176bc3372b5209fb5f4cd942',
    'docs/gallery/media/a7332dc5f59f75d06f2c65014d789f7459436ae510aa19e5132fe0bff90ab81b.webp': 'a7332dc5f59f75d06f2c65014d789f7459436ae510aa19e5132fe0bff90ab81b',
    'docs/gallery/media/d3fda69a080d2528723b341d93f9c765bc1ac85311d0850bceed1fced955d8cb.webp': 'd3fda69a080d2528723b341d93f9c765bc1ac85311d0850bceed1fced955d8cb',
})

# Exact merged mission summary: preserves concurrent action2/radial boundaries;
# same existing probable alias, no new corpus or confirmed attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/MISSION_PROGRESSION.md'].add('80e06a7a9c3314acc00a01abf06bc60b39afbbd5bff1058f95265d88b745b734')

# Reviewed concurrent public navigation summaries: bounded Kabuto jump and
# Delphi display/water routes retain unknown identities and existing aliases.
# No raw corpus, new ABI/layout or attribution promotion. Exact path/blobs only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    'f29791931c1203c10e36f3aa779494159c90bdb5696adcaf9ebfbdf2752c24af',
    'fbb49d51abb611a3ecb587075dfa1a879e0c99bdcd535b276d278de63028d27c',
    'db32f55bc58b482c0b7f1eb0c10248120667becb0c09653e9f8b86ccfa43862b',
})

# Visually inspected exact-build Bevy pistol-contact display copy; VP8-only.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/f6f6273f3cdc05ea6284de44a25805e9927d839af864c5e6c87932927fbb97dd.webp'] = 'f6f6273f3cdc05ea6284de44a25805e9927d839af864c5e6c87932927fbb97dd'

# Reviewed concurrent public Kabuto display copy: exact VP8-only bytes and
# inspected post-recovery image, with supplied-input/fidelity limits retained.
# This admits no corpus, executable or other image/path.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/35a51080b2ac34d2dc549a3f0ab4f7cb6a2796092e90c89cae39d4afbe7aa4fa.webp'] = '35a51080b2ac34d2dc549a3f0ab4f7cb6a2796092e90c89cae39d4afbe7aa4fa'

# Visually inspected actual-build Kabuto display copy, VP8-only; exact bytes/path.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/4765a84a40bb64bc98bffa47328ef94f7ed4bd2e9010c29eac27adc9ff99b894.webp'] = '4765a84a40bb64bc98bffa47328ef94f7ed4bd2e9010c29eac27adc9ff99b894'

# Reviewed concurrent bounded Kabuto range navigation and NPC path/house
# prerequisite summary. Unknown attributions and failed/runtime limits remain;
# exact historical prose blobs at their sole paths, no corpus/ABI allowance.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '6557407f359d296e2ef9fb3e2faf9a69c9ede9c19c7e27865e0939ac09c0be98'
)
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add(
    '11e0ea7a4c014742edf2a607959c1e41f148ffc823b876fe0dc249853898f35f'
)
# Reviewed exact follow-up: failed NPC encounter and retained shot-failure
# bookkeeping, same bounded aliases and explicit missing-impact prerequisite.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add(
    'fee566e0b942434fefa097df848b52407733bbbe1dd4b47c4a3ed74447c76653'
)

# Exact NPC path-method revisions: four retained PC aliases and qualified
# prototype PS2 candidates only; no native listing, corpus or confirmed match.
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/OWNED_NPCS.md', set()).update({
    'fee566e0b942434fefa097df848b52407733bbbe1dd4b47c4a3ed74447c76653',
    '11e0ea7a4c014742edf2a607959c1e41f148ffc823b876fe0dc249853898f35f',
    '9897376f20619b012e8c9597cc76ef8eb0e3b2fa5be197ca7baf7bb9c7f1acd8',
    '99a048aa836aaba9bb4978c345680d6d4c7ab43cc6a97370042d9de0ca275478',
    'f7cd2205c7003c8ee7f4b2a51172a4ba31d4ed48ccc7b30cafadce34d4483539',
    'd353047179e6cffb595a256de0bf18942f02e6cb83e4c867906a5bba89268e23',
})

# Exact current NPC path/encounter receipt; the same four minimal PC aliases.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('f7bfe76f4d97282c5975482945c19b218abcea351d6f83a7ba5937d67d50d225')
# Visually inspected actual-build NPC display copy; VP8-only, exact bytes/path.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/24ab78579b295bce8096e81fc07bca6888099fc255f82237a7a8b8610377a33b.webp'] = '24ab78579b295bce8096e81fc07bca6888099fc255f82237a7a8b8610377a33b'


# Reviewed shop/inventory navigation delta: literal ELF names, unknown
# attributions and bounded component links only. Existing aliases preserved;
# no native listings, raw tables, assets or new ABI claim. Exact blob/path only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('4e2fa8826e29a708924d686fe422b2e0c4ce18a1cf1bdb43a196ed8752254f1e')
# Exact NPC declared-impact receipts: retained minimal aliases and qualified
# runtime/failed-control summaries only; no corpus or native listing.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].update({
    'df9a42a336c8308a356ae64461d030fa98fa2f7b1e513482fbac41c360536b07',
    '1a87a688124edeb31bf9af7d36aa60fc23de9e8e1f848bfab636b8e1d17eef98',
    '84970bf3cadb2be86344a0a40a412ce2a1d1ed0ef7d9db1b2b3119c30a577601',
})
# Visually inspected actual-build NPC display copy; VP8-only, exact bytes/path.
# Reviewed concurrent Kabuto range-owner navigation: shared ANM cache and
# flagged-prefix scope, unchanged unknown route; exact historical prose only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add(
    '68298901d6517495024846f7db7531d8b4108370c701e5204f6e4f498f089252'
)

# Exact concurrent public navigation revisions, reviewed against their already
# reviewed parents: qualified unknown search routes and adapter links only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '6557407f359d296e2ef9fb3e2faf9a69c9ede9c19c7e27865e0939ac09c0be98',
    'b5e7fde7d0a631a4d7a8ecf3273dc735d3e81dc1943fa481b415ffe2529288d9',
    'b9c32b691cc95ef12ee42b768a179abcb43ab2dbdc3bb8718938e47d7a6c44d1',
    'c3dfa11a9604495c4efd5f569a40e92f3d9501b1882caef4335aa32036324cac',
})

# Exact NPC declared-impact receipts: retained minimal aliases and qualified
# runtime/failed-control summaries only; no corpus or native listing.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].update({
    'df9a42a336c8308a356ae64461d030fa98fa2f7b1e513482fbac41c360536b07',
    '1a87a688124edeb31bf9af7d36aa60fc23de9e8e1f848bfab636b8e1d17eef98',
    '84970bf3cadb2be86344a0a40a412ce2a1d1ed0ef7d9db1b2b3119c30a577601',
})
# Visually inspected actual-build NPC display copy; VP8-only, exact bytes/path.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/6139a4be6abc7abad04ea40a0bc57f4e0c1766cf65768e204fee34c592813d08.webp'] = '6139a4be6abc7abad04ea40a0bc57f4e0c1766cf65768e204fee34c592813d08'

# Exact concurrent public navigation revisions, reviewed against reviewed parents:
# source adapter/range links and qualified unknown routes, no new attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '451e9e9118b6498b207f8eeeca450e3068d5a69807523b898de3662cc131f1cf',
    '458bdf8077d6f6eaee1c1d33ec23bc6f717eba50090479b6f4442bcda92f19d9',
    '68298901d6517495024846f7db7531d8b4108370c701e5204f6e4f498f089252',
})

# Reviewed ammunition-depletion navigation delta: one literal unknown route;
# existing aliases and bounded runtime limitations retained, exact blob only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('984d1a7cdca9c3fffc789366c97ba85096d1b1df81f814dcef0a2e3d23700290')

# Reviewed fixed-speed navigation addition: unknown prototype attribution,
# PC control scope only; earlier minimal aliases retained. Exact blob/path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('91043e18895bcee16c860f74eb138f554acfb8a03e3ab69dcbd138cc33b2cfa6')


# Reviewed minimal weapon-selection navigation; all attributions unknown,
# prior aliases unchanged, no native listing or broader path exemption.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('4922f5873b6794a117a3d168891ed0f9744142b361c1d58e26f4cd1082bb687f')
# Exact reviewed state0 receipt: existing aliases, no raw native evidence.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('5689eb275e3a231a483bae324a4378011d6e3b253e27f1f3d523798146384628')

# Exact concurrent navigation diffs: qualified unknown routes/adapter links only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '5b94a6362d4afcb231e777ba27eba8b1add1cd1a6e5ad3db3cd5bc9b94cfc8d9',
    'f83c1d0cf737bd57643ad5c8f9395354fa055c149c587222bd260f451a735b23',
    '866efba509ee6aa4b3a9832e461bab9810e75d0dda9c68cade27436033a08e01',
})
# Visually inspected concurrent Kabuto display copy, VP8-only; exact bytes/path.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/56d961f06468bf73598eca139da140b2b493b927836db1ba8b8d4351ec14b728.webp'] = '56d961f06468bf73598eca139da140b2b493b927836db1ba8b8d4351ec14b728'

# Exact final state0/runtime receipt, retained minimal aliases only.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('1ae79722adaa2c1a15ae7571519ab86366730ed56a0f3b8bb0328aa402223802')

# Exact concurrent swimming-composition navigation diff: unknown attribution
# and adapter links only; reviewed against the previously pinned parent.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('ac560be04f91c164c623b00e475322a5c1887e822fa321934853d2129cafbbdd')

# Exact held-player scene-parent receipt: retained minimal aliases and qualified
# runtime/failed-control summaries only; no native listing or corpus.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('739795ad5d466c2646c199182c9105514c438d3cc494eb3c2196b2d87e70b6bd')

# Reviewed concurrent Kabuto game-only VP8 display copy, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/fc1449ffd8beaa7510b9c158770e7c86415b1b41df54bdf76a8b1f1ea78ed27c.webp'] = 'fc1449ffd8beaa7510b9c158770e7c86415b1b41df54bdf76a8b1f1ea78ed27c'

# Reviewed minimal camera-point navigation routes; unknown correspondences only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('f707ed900b3c1ed0e81a6c3f6a5b26f4ec2649ed3c5e31aa187e994fb91875c6')

# Reviewed independently written point provider; only three retained PC aliases.
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-game/src/delphi_target_camera.rs', set()).add('1ebce0019b5e2bbef9c27f9ac2752a1d14e39caa598588c6074321e1a622f3b8')

# Reviewed minimal item-access navigation: unknown consumer/command identities.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('c525dca67999c8fd5bd08e4ea8461d8292866f23de2f01695bbe81ef213506c5')

# Reviewed concurrent Kabuto contact/shop navigation diffs: qualified unknown
# source routes only, no corpus/ABI/attribution expansion; exact path and blobs.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({'2a50f87937909339320be261eb47c03215d73a8cee9fd141ccb441fa5fe264da', '74b658c2db5a9f28f7a0f57fb1c90e1b9813ea9bf238394d0284e8eafc1ceeea'})

# Reviewed concurrent held-melee scope: explicit unverified/failed acceptance,
# retained minimal PC aliases only; exact blob and sole public path.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('5db69db9f69b7872c7a6526f7b706704c199575a74b734bad9a581fa7f0aa7ef')

# Reviewed exact concurrent Ripper runtime receipt and unverified held-hit limits.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('388881a7e000c6f239b5522497982c7b08ae8f05b2683d84c87ed15aff16cf78')

# Reviewed dialog-level navigation and retained PC aliases; all correspondences
# remain unknown, with no corpus, signature or prototype ABI export.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('89ce91801742514524130f12512f8c45e5eecfaa9ee6a00f7ac51fe3c2948d14')


# Reviewed concurrent minimal NPC receipts and unknown navigation routes only.
# Exact parent diffs contain no corpus, native listing or new attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].update({
    'e1dd0f673b4a6441bee916e9e85602a3aa81391f5e9945645e68631d7f597419',
    'd8f38d1139846cb5907a022085b388eeee435013a6f0c0af61e6360001630026',
    'f5a9646b1e413a307ed002fb5131660cb88d7ad4d75b65dc18762448241d3c1c',
    '7469a396298939758403846d9886e9f10679dd00bd50f7774a57030960177c0d',
    'bb2e10f0c4776bd44c0383e244d85a874b8c6bc2ecddee3e7c3854bd0cbb6784',
})
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '75aa551ed9758f2f2cce6b41a586d81a211b7da99b5eeee72b1548e028d31fb6',
    '668b1eb9338f03aeebfc3e00feee3f9eae3cb3af047f39d1259074106a81c50c',
    'c9782a27cb570ea67681fd14d31e0a0107a30b9459103ddde9e41809ab9d7c34',
})
# Visually inspected game-only NPC display copy; VP8-only, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/953bfe3b5bf6e04caac54fa3b111846048fdb50cda3b2c71ed12c92e812593c2.webp'] = '953bfe3b5bf6e04caac54fa3b111846048fdb50cda3b2c71ed12c92e812593c2'

# Reviewed minimal canonical camera-owner navigation: literal prototype name,
# unknown attribution and explicit reference/startup/dispatch limitations only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('220b96ca26e2b226f9d92966f4ffc1623efc35c75253a573d3058acf52eaa19e')

# Reviewed minimal input-context navigation: no selected prototype identity,
# source ownership link and explicit device/query/UI/clock limitations only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('0b8c03b3b8543ce205c80f536607f277c1cedd3b627a976a6c6b511024896057')

# Reviewed exact concurrent NPC runtime receipt: retained minimal aliases and
# explicit supplied-command/rendered limits; no corpus or new attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('4ca5f71cf88112eac457afa44794fb73706f08c3b683747da3e9e066dae99e0c')
# Visually inspected game-only display copy, VP8-only, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/db93c0702010650f62a4ea6bcee3b2e965aa2565c63726a13707bc48e33574f0.webp'] = 'db93c0702010650f62a4ea6bcee3b2e965aa2565c63726a13707bc48e33574f0'

# Reviewed minimal process-clock navigation: unknown attribution, actual source
# ownership links and explicit nested-UI/scheduling/ABI limitations only.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('4da36c4b90df85e2cd228883984df8733b8d55f681c80fff61518655c7e0ece2')

# Reviewed exact concurrent pickup-notice prose: corrected semantic aliases,
# unknown attribution and bounded source-only acceptance, no corpus export.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('5864e87db2fa7e1d43a9d15929a4a85d2adbb9433aaebab3f027272f6d2a98de')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('722fd1271aa1b64400a88d936419e84ae71adae3d31ade95ac2db3cdbab08a2a')
# Visually inspected concurrent Kabuto game-only VP8 display, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/4eccf2a2fe8392dc6639bced227572bc69bcca84abe2eadf752c9cd004e0ce77.webp'] = '4eccf2a2fe8392dc6639bced227572bc69bcca84abe2eadf752c9cd004e0ce77'
# Exact pixel-preserving Bevy display copy; lossless VP8L only, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/7c5cb86789d04c823eefe82495cc4a1f56ebe973c44e8f8b016042ebd9a919ca.webp'] = '7c5cb86789d04c823eefe82495cc4a1f56ebe973c44e8f8b016042ebd9a919ca'

# Exact reviewed concurrent health-guide source scope: retained aliases,
# unknown attribution and explicit constructor/request/world limitations only.
# Inspected combined Kabuto/main camera display copy; exact source-build receipt.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/afa8a6798239bf203362c1a1b6fb49686b73f45d81e4a3b1225a2059a412d9f0.webp'] = 'afa8a6798239bf203362c1a1b6fb49686b73f45d81e4a3b1225a2059a412d9f0'

# Exact reviewed normal Kabuto strength navigation: qualified unknown route,
# bounded caller controls and command-only CPU contact, no new attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('7207344ecc818e148b84468fbfbc79c6a26eb229e8ee68e70ec1bf8666377f33')

# Exact concurrent public clock-navigation addition: qualified unknown route,
# seven prose lines against the previously reviewed Delphi document.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('4da36c4b90df85e2cd228883984df8733b8d55f681c80fff61518655c7e0ece2')

# Reviewed ordinary Kabuto wrapped-miss navigation summary only; no corpus export.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('20d80027b1c77d298bf3d6327fdaee63d20b1e35b4a901558b4dcba6332cb4b1')
# Visually inspected Delphi Bevy display copy: a single VP8L chunk, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/7c5cb86789d04c823eefe82495cc4a1f56ebe973c44e8f8b016042ebd9a919ca.webp'] = '7c5cb86789d04c823eefe82495cc4a1f56ebe973c44e8f8b016042ebd9a919ca'
# Reviewed exact combined-main local NPC receipt; no new native attribution.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('19d680d14705b4ba06806b77db2177e985ff30ae1aab3bd217af58dfe8265b3f')

# Exact retained health-stage summaries reviewed against their parent; unknown
# navigation routes and bounded constructor/CPU evidence, no corpus or readiness.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('359ce30200273f112f882642729f96839041dbfecff6839e0a7ccf1d8fd7f7a4')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('8d104c79982996fa303cdc111929404c00f82c7c43df8b2e7887eb35ba6ea618')
# Visually inspected combined-build Kabuto display: VP8-only, no metadata.
REVIEWED_HISTORICAL_IMAGES['docs/gallery/media/afa8a6798239bf203362c1a1b6fb49686b73f45d81e4a3b1225a2059a412d9f0.webp'] = 'afa8a6798239bf203362c1a1b6fb49686b73f45d81e4a3b1225a2059a412d9f0'

# Exact reviewed concurrent navigation revisions: bounded fixed-speed command
# and retained Kabuto strength definitions, unknown attribution and explicit
# supplied/world/input/fidelity limits. No corpus or signature confirmation.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '91043e18895bcee16c860f74eb138f554acfb8a03e3ab69dcbd138cc33b2cfa6',
    '7207344ecc818e148b84468fbfbc79c6a26eb229e8ee68e70ec1bf8666377f33',
})

# Reviewed forced-view navigation: literal prototype vocabulary routes, existing
# minimal PC aliases, unknown attribution and explicit control/renderer limits.
# Exact normalized Git blob at this sole path; no corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('80dd1c5cc34079b513e05edea2d9767614745161e5448300a2a111e63fca23a9')
# Reviewed item inventory navigation: prototype pickup/award/slot names only;
# no new native identity. Exact Git blob.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('2b145b431838ae4952b3a7de0fd4309eeab28bea2c0873f8f4f92d3f489fd591')

# Reviewed lists retained from the origin/main merge: exact revisions
# already reviewed on main, unchanged here.

REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/OWNED_NPCS.md', set()).add('0938e5946dea9af283425f23b4b5eb7cda10eecb3982e6b078da28eb9698fc94')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/OWNED_NPCS.md', set()).add('19d680d14705b4ba06806b77db2177e985ff30ae1aab3bd217af58dfe8265b3f')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).add('20d80027b1c77d298bf3d6327fdaee63d20b1e35b4a901558b4dcba6332cb4b1')
REVIEWED_ATTRIBUTION_LABELS.setdefault('docs/SYMBOL_NAVIGATION.md', set()).add('4922f5873b6794a117a3d168891ed0f9744142b361c1d58e26f4cd1082bb687f')
# Reviewed merge union of that document: the forced-view section above over the
# exact main revision already pinned. Sole path, no corpus or ABI.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('52cd8bebd4a36e095790489ca9211f6634d65f75a54b85638e55610369060753')

# Reviewed exact merge of this lane's health prose with public main: both parents
# were already pinned; the merged documents add no PC alias, listing, corpus,
# private path or attribution change. Exact Git blobs at these sole paths.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('2807307c2c7ac6ac2e43fb18cc4321eb8390445a0e73de19bd6c3be43bdfd2b3')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('848a8e671b96c667b3caf47ff30f4d1fc4a2d08ba1f754b099e9874dc8850996')


# Reviewed 6 December: this lane's health prose and the one comment naming the
# item ground wrapper (later reworded), plus the Delphi forced-view navigation
# paragraph and its mechanical merge with main. Exact Git blobs at sole paths;
# no corpus, private path or attribution change.
REVIEWED_ATTRIBUTION_LABELS['docs/OWNED_NPCS.md'].add('d486f8b049f5404f243d19388fc2780df37ba59f3280402d710a0e4bd58dc62d')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('03cfb3da28a301762918a188376b6aed83bccbc8bec1de45c10d52bbad883067')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('52cd8bebd4a36e095790489ca9211f6634d65f75a54b85638e55610369060753')
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].add('80dd1c5cc34079b513e05edea2d9767614745161e5448300a2a111e63fca23a9')
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-app/src/mission_runtime/rippers/health.rs', set()).add('7b6b58040c4dcbf04dde9cde7aae104073e507d9d08c0b714ed825ca0ae6ce83')
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-app/src/mission_runtime/rippers/health.rs', set()).add('ceb7b898c5e56b93f7375e6ebeefa453540dce78d5946a2c489562548e8cad75')
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-app/src/mission_runtime/rippers/health.rs', set()).add('6886f0202d715909ce2a6d0e0f25d5f7571abada89150ac7cdf8935037283e94')
REVIEWED_ATTRIBUTION_LABELS.setdefault('crates/giants-app/src/mission_runtime/rippers/health.rs', set()).add('25a63f656480c74fcd418341203b06b8627a2f2164f53409aa1bcfe814c7c6d6')


# Reviewed combined-lane integration, 6 December: each blob is the line-for-line
# union of its two reviewed parent versions (verified: no added line, no lost
# common line). Existing aliases and unknown routes only; no new label or path.
REVIEWED_ATTRIBUTION_LABELS['docs/SYMBOL_NAVIGATION.md'].update({
    '204dde07ae0df65222af597a3ded8df381ab51facff65df4c46280ffc1ad012c',
    'af4b8096a1113c9216cd0361649d4f40742a5d84d00a78b9838f6690c4295483',
    '9791447b239afd234dc6650c3ecb009f5a94f086673b7cb91072e5ac5d7b0254',
    '0d597628bf27b158577ce1f47c73a96f98ca08709575690a1ca7dbaa77d879a1',
})


if __name__ == '__main__':
    main()
