# MaineIFW Breeding Bird Atlas — Adopted

WorldWideView Rust data-source package for `arcgis.5f7b45b2d8f7.l1`.

ArcGIS FeatureServer layer 'Adopted' from 'MaineIFW_Breeding_Bird_Atlas'. This project will provide a comprehensive understanding of the abundance and distribution of Maine's bird populations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f7b45b2d8f7403b8ef562632917e47c
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/MaineIFW_Breeding_Bird_Atlas/FeatureServer
- Layer: `Adopted` (`esriGeometryPolygon`)
- Owner: `Amy.McLaughlin@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
