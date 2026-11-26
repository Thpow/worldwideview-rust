# Klimaateffectatlas - Tekort oppervlaktewater — Gemiddeld jaar Huidig

WorldWideView Rust data-source package for `arcgis.578934119abb.l12`.

ArcGIS FeatureServer layer 'Gemiddeld jaar Huidig' from 'Klimaateffectatlas - Tekort oppervlaktewater'. Deze kaartlagen tonen de gebieden waar oppervlaktewatertekorten kunnen optreden in zowel extreem als gemiddeld droge zomers, zowel in het huidige klimaat als in het klimaat van 2050. Specifiek worden de tekorten weergegeven voor extreem droge jaren en gemiddeld droge jaren in beide klimaatscenario's.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=578934119abb44188a96b44f735c6d89
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/Klimaateffectatlas_Tekort_oppervlaktewater/FeatureServer
- Layer: `Gemiddeld jaar Huidig` (`esriGeometryPolygon`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
