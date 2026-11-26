# Viimeaikaiset hurrikaanit, taifuunit ja syklonit — Observed Position

WorldWideView Rust data-source package for `arcgis.72738398a130.l0`.

ArcGIS FeatureServer layer 'Observed Position' from 'Viimeaikaiset hurrikaanit, taifuunit ja syklonit'. Trooppisten myrskyjen (hurrikaanit, taifuunit, syklonit) etenemisjäljet ja sijainnit viimeiseltä hurrikaanikaudelta Atlantilla, Tyynellä valtamerellä ja Intian valtamerellä. Aineisto on National Hurricane Centerin (NHC) ja Joint Typhoon Warning Centerin (JTWC) tarjoamaa.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72738398a130412d8ba1451001ee8614
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Recent_Hurricanes_v1/FeatureServer
- Layer: `Observed Position` (`esriGeometryPoint`)
- Owner: `heikkinen_demo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
