# Public Emergency Map Traffic Control View — Traffic Control

WorldWideView Rust data-source package for `arcgis.205a5b50ebf7.l0`.

ArcGIS FeatureServer layer 'Traffic Control' from 'Public Emergency Map Traffic Control View'. Current road closure points established by authorities, prohibiting traffic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=205a5b50ebf7454ea5d7830f68752a92
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Public_Emergency_Map_Traffic_Control_View/FeatureServer
- Layer: `Traffic Control` (`esriGeometryPoint`)
- Owner: `laco_eoc_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
