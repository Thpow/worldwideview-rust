# Service Areas — Parking Restrictions

WorldWideView Rust data-source package for `arcgis.3be696086744.l1`.

ArcGIS FeatureServer layer 'Parking Restrictions' from 'ServiceAreas'. A feature layer used to store parking restrictions and service district information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3be6960867444bf48af4ed2f5b6686f3
- Service: https://services5.arcgis.com/JisFYcK2mIVg9ueP/arcgis/rest/services/ServiceAreas_456f9c19ac4b4b3ea759b7671f931314/FeatureServer
- Layer: `Parking Restrictions` (`esriGeometryPolyline`)
- Owner: `jvalen@bendoregon.gov_bendoregon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
