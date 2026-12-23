# Verkkosivuston ulkoinen tarkistus

Mitä sivustosta voidaan todeta ulkoa päin, ilman pääsyä palvelimelle tai lähdekoodiin. Lista käydään läpi vaihe kerrallaan, ja jokaisesta vaiheesta kirjataan menetelmä, tulos ja korjaukset.

Tarkistukset ovat kevyitä ja lukevia. Ne on tarkoitettu omalle sivustolle tai sivustolle, jonka omistajalta on lupa.

**Työkalussa:** kyllä = `seo:check` tarkistaa jo, osin = tarkistaa osan, ei = toistaiseksi käsin.

## Vaihe 1: Tavoitettavuus ja HTTPS

| Tarkistus | Työkalussa | Tulos 23.12.2026 |
| --- | --- | --- |
| Etusivu vastaa (HTTP 200) | kyllä | OK, mutta ei joka kerta |
| `http://` ohjautuu `https://`-osoitteeseen | kyllä | OK |
| `www` ja ilman `www` päätyvät samaan osoitteeseen | kyllä | avoin (aikakatkaisu) |
| TLS-varmenne on voimassa, ja milloin se vanhenee | kyllä | avoin (aikakatkaisu) |
| Olematon sivu palauttaa 404 | kyllä | avoin (aikakatkaisu) |

**Menetelmä:** `seo:check` GitHub Actionsissa. Kohde `https://mikromike.fi/`.

**Havainto:** iltapäivän ajoissa yhteys ensin torjuttiin (connection refused), ja seuraavassa ajossa kaksi tarkistusta onnistui ennen aikakatkaisuja. Aamun ajoissa 40 sivua vastasi. Syytä ei tiedetä.

**Selvitettävä:** palvelimen ja palomuurin lokit ajojen ajalta (estetäänkö toistuvat pyynnöt tai ulkomaiset osoitteet?) sekä vastaako sivusto samaan aikaan muualta.

## Vaihe 2: Löydettävyys hakukoneissa

| Tarkistus | Työkalussa |
| --- | --- |
| `robots.txt` löytyy eikä estä tärkeitä sivuja | osin (vain löytyminen) |
| Sivustokartta löytyy ja sen osoitteet toimivat | osin (vain `/sitemap.xml`) |
| `noindex`-merkinnät ovat vain siellä, missä kuuluu | kyllä (merkinnät listataan) |
| Canonical-osoite on määritelty | osin (vain olemassaolo) |
| Kieliversiot on merkitty (`hreflang`) | ei |

## Vaihe 3: Sivujen perustiedot

| Tarkistus | Työkalussa |
| --- | --- |
| Jokaisella sivulla on kuvaava ja oma otsikko (`<title>`) | kyllä |
| Jokaisella sivulla on oma meta-kuvaus | kyllä |
| Yksi pääotsikko (`<h1>`) | kyllä |
| Sivun kieli on merkitty (`<html lang>`) | kyllä |
| Jakotiedot (Open Graph) | ei |
| Rakenteinen data, esim. `LocalBusiness` | ei |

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
