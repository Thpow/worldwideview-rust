# US Solar farms

WorldWideView Rust data-source package for `arcgis.f848a1854910.l0`.

ArcGIS FeatureServer layer 'US_Solar_farms' from 'US Solar farms'. US Solar farms via USPVDB

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f848a1854910479982798c46cf557151
- Service: https://services1.arcgis.com/6ItOFXGFmdtfeOZb/arcgis/rest/services/US_Solar_farms/FeatureServer
- Layer: `US_Solar_farms` (`esriGeometryPolygon`)
- Owner: `cel22011_connecticut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
