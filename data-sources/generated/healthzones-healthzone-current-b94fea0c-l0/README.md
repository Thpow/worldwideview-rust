# HealthZones — HealthZone Current

WorldWideView Rust data-source package for `arcgis.b94fea0ceeaf.l0`.

ArcGIS FeatureServer layer 'HealthZone_Current' from 'HealthZones'. Health zones with associated COVID-19 data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b94fea0ceeaf482a81081a372b6be8e1
- Service: https://services5.arcgis.com/WO0dQcVbxj7TZHkH/arcgis/rest/services/HealthZones/FeatureServer
- Layer: `HealthZone_Current` (`esriGeometryPolygon`)
- Owner: `GeoOps_DPSNB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
