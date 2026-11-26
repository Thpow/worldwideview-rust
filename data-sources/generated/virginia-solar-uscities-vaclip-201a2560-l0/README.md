# Virginia Solar — USCities VAClip

WorldWideView Rust data-source package for `arcgis.201a2560afb3.l0`.

ArcGIS FeatureServer layer 'USCities_VAClip' from 'Virginia_Solar'. Solar farms in Virginia larger than 1 megawatt

- ArcGIS item: https://www.arcgis.com/home/item.html?id=201a2560afb34b8caa19f98709c31f66
- Service: https://services.arcgis.com/ak2bo87wLfUpMrt1/arcgis/rest/services/Virginia_Solar/FeatureServer
- Layer: `USCities_VAClip` (`esriGeometryPoint`)
- Owner: `SAL.Archives_urichmond`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
