# Canals by Navigation — Canals by navigations

WorldWideView Rust data-source package for `arcgis.f3c249d59f0b.l4`.

ArcGIS FeatureServer layer 'Canals by navigations' from 'Canals by Navigation'. Line dataset showing canals/waterways by named navigation on the Trust network as recorded in our master database by Trust engineers/inspectors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3c249d59f0b464d8b09d25e39305a99
- Service: https://services.arcgis.com/DknzyjEEie5tEW0u/arcgis/rest/services/Canals_by_Navigation_(Lines)/FeatureServer
- Layer: `Canals by navigations` (`esriGeometryPolyline`)
- Owner: `gis_bw`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
