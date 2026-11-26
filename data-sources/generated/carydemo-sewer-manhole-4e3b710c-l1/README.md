# CaryDemo — Sewer Manhole

WorldWideView Rust data-source package for `arcgis.4e3b710c66f4.l1`.

ArcGIS FeatureServer layer 'Sewer Manhole' from 'CaryDemo'. Demo service based on Cary, NC GIS data This data should not be used in anyway way other than for demo purposes of Brightly Software applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e3b710c66f446a9b27f6335a9c344e3
- Service: https://services1.arcgis.com/2AtcsBKgvgO5BlAP/arcgis/rest/services/CaryDemo/FeatureServer
- Layer: `Sewer Manhole` (`esriGeometryPoint`)
- Owner: `Mike.Murphy_Brightly`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
