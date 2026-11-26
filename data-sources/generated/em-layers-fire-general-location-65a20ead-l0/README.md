# EM Layers — Fire General Location

WorldWideView Rust data-source package for `arcgis.65a20eadeca1.l0`.

ArcGIS FeatureServer layer 'Fire General Location' from 'EM Layers'. Manually updated elements in the Crook County Emergency Wildfire Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65a20eadeca144aba8c1314e24b054ae
- Service: https://services9.arcgis.com/UuDCSelW0J9DF8Nq/arcgis/rest/services/EM_Layers_New/FeatureServer
- Layer: `Fire General Location` (`esriGeometryPoint`)
- Owner: `crookcountygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
