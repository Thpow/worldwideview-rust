# Global Water Access — Global Wat Access

WorldWideView Rust data-source package for `arcgis.82f05f61fdeb.l0`.

ArcGIS FeatureServer layer 'GlobalWatAccess' from 'Global_Water_Access'. World Health Organization's global health data from the DALY burden of disease program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82f05f61fdeb4ec09ebe62f0b5f41799
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/Global_Water_Access/FeatureServer
- Layer: `GlobalWatAccess` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_EnvScience`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
