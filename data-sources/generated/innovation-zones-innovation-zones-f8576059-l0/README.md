# Innovation Zones

WorldWideView Rust data-source package for `arcgis.f8576059ed16.l0`.

ArcGIS FeatureServer layer 'Innovation_Zones' from 'Innovation_Zones'. Innovation Zone boundaries designate areas for concentrating benefits and incentives from EDA and other state agencies related to promotion of technology and research industries and collaboration with research universities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8576059ed164b00bf986e5fe620e3e8
- Service: https://services3.arcgis.com/SEYlksmdoU3040Qd/arcgis/rest/services/Innovation_Zones/FeatureServer
- Layer: `Innovation_Zones` (`esriGeometryPolygon`)
- Owner: `NJEDAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
