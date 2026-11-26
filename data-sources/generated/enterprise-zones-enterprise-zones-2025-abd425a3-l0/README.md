# Enterprise Zones — Enterprise Zones 2025

WorldWideView Rust data-source package for `arcgis.abd425a353b1.l0`.

ArcGIS FeatureServer layer 'Enterprise Zones 2025' from 'Enterprise Zones'. Oregon's enterprise zones offer a unique resource to Oregon communities, and an excellent opportunity for businesses growing or locating in Oregon. Primarily, enterprise zones exempt businesses from local property taxes on new investments for a specified amount of time, which varies among the different zone programs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abd425a353b14ec7912689c65f91123e
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/EnterpriseZones2023/FeatureServer
- Layer: `Enterprise Zones 2025` (`esriGeometryPolygon`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
