# Verkkosivuston ulkoinen tarkistus

Mitä sivustosta voidaan todeta ulkoa päin, ilman pääsyä palvelimelle tai lähdekoodiin. Lista käydään läpi vaihe kerrallaan, ja jokaisesta vaiheesta kirjataan menetelmä, tulos ja korjaukset.

Tarkistukset ovat kevyitä ja lukevia. Ne on tarkoitettu omalle sivustolle tai sivustolle, jonka omistajalta on lupa.

**Työkalussa:** kyllä = `seo:check` tarkistaa jo, osin = tarkistaa osan, ei = toistaiseksi käsin.

## Vaihe 1: Tavoitettavuus ja HTTPS

| Tarkistus | Työkalussa | Tulos 26.12.2026 |
| --- | --- | --- |
| Etusivu vastaa (HTTP 200) | kyllä | OK |
| `http://` ohjautuu `https://`-osoitteeseen | kyllä | OK |
| `www` ja ilman `www` päätyvät samaan osoitteeseen | kyllä | OK, `www` ohjataan |
| TLS-varmenne on voimassa, ja milloin se vanhenee | kyllä | OK, 42 päivää jäljellä |
| Olematon sivu palauttaa 404 | kyllä | OK |

**Menetelmä:** `seo:check` GitHub Actionsissa. Kohde `https://mikromike.fi/`.

**Korjattu 26.12.:** palvelimen oma estosäännöstö pysäytettiin, ja `www` ohjataan nyt osoitteeseen ilman `www`-alkua (aiemmin HTTP 500).

## Vaihe 2: Löydettävyys hakukoneissa

| Tarkistus | Työkalussa | Tulos 26.12.2026 |
| --- | --- | --- |
| `robots.txt` löytyy eikä estä tärkeitä sivuja | osin (vain löytyminen) | löytyy, sisältöä ei vielä arvioitu |
| Sivustokartta löytyy ja sen osoitteet toimivat | osin (vain `/sitemap.xml`) | OK, 24 osoitetta (kaikkia ei testattu) |
| `noindex`-merkinnät ovat vain siellä, missä kuuluu | kyllä (merkinnät listataan) | OK, vain hakutulossivuilla |
| Canonical-osoite on määritelty | osin (vain olemassaolo) | OK, löytyy |
| Kieliversiot on merkitty (`hreflang`) | ei | avoin |

**Korjattu 26.12.:** sivustokartta luotiin ja ajastettiin päivittymään joka yö, ja `robots.txt` viittaa nyt siihen.

**Jäljellä:** kartan lähettäminen Google Search Consoleen ja Bing Webmaster Toolsiin.

## Vaihe 3: Sivujen perustiedot

| Tarkistus | Työkalussa |
| --- | --- |
| Jokaisella sivulla on kuvaava ja oma otsikko (`<title>`) | kyllä |
| Jokaisella sivulla on oma meta-kuvaus | kyllä |
| Yksi pääotsikko (`<h1>`) | kyllä |
| Sivun kieli on merkitty (`<html lang>`) | kyllä |
| Jakotiedot (Open Graph) | kyllä |
| Rakenteinen data, esim. `LocalBusiness` | osin (vain JSON-LD: tyypit ja JSON-syntaksi) |

**Tulokset:** odottavat ajoa oikeaa sivustoa vastaan.

## Vaihe 4: Linkit ja sisältö

| Tarkistus | Työkalussa |
| --- | --- |
| Sisäiset linkit toimivat | kyllä |
| Ulkoiset linkit toimivat | ei |
| Kuvilla on `alt`-teksti | kyllä |
| Yhteystiedot löytyvät helposti | ei |
| Tietosuojaseloste on saatavilla | ei |

## Vaihe 5: Mobiili ja suorituskyky

| Tarkistus | Työkalussa |
| --- | --- |
| `viewport`-määrittely mobiilia varten | ei |
| Vastausaika | ei |
| Pakkaus (gzip tai Brotli) ja välimuistiotsakkeet | ei |
| Core Web Vitals (PageSpeed Insights) | ei (käsin) |

## Vaihe 6: Turvallisuuden perusasiat

| Tarkistus | Työkalussa |
| --- | --- |
| `Strict-Transport-Security` | ei |
| `Content-Security-Policy` | ei |
| `X-Content-Type-Options` | ei |
| Evästeiden `Secure`- ja `HttpOnly`-määreet | ei |
| Palvelinohjelmiston versio ei näy otsakkeissa | ei |

## Vaihe 7: Verkkotunnus ja sähköposti

| Tarkistus | Työkalussa |
| --- | --- |
| SPF-tietue | ei |
| DMARC-tietue | ei |
| DKIM (vaatii valitsimen tai saapuneen viestin) | ei |
| Verkkotunnuksen vanhenemispäivä | ei |

## Mitä ulkoa päin ei nähdä

- Palvelimen ja ohjelmistojen päivitystila kokonaisuutena
- Varmuuskopiot ja lokit
- Käyttöoikeudet ja salasanakäytännöt
- Todelliset hakusijoitukset ja kävijämäärät (Search Console, Bing Webmaster Tools, analytiikka)
