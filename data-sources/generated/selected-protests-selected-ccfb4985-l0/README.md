# Selected Protests — selected

WorldWideView Rust data-source package for `arcgis.ccfb49850eb1.l0`.

ArcGIS FeatureServer layer 'selected' from 'Selected Protests'. Selected protests (and one march) for "Be The Change" GeoInquiry. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccfb49850eb14a7dbf0324cd3bf77c1b
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/selectedProtests5/FeatureServer
- Layer: `selected` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_Govt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
