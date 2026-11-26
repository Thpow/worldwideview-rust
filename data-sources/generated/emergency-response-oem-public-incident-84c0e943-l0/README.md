# Emergency Response OEM Public — Incident

WorldWideView Rust data-source package for `arcgis.84c0e9437482.l0`.

ArcGIS FeatureServer layer 'Incident' from 'Emergency Response OEM Public'. This service contains information regarding wildfires in urban areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84c0e943748242989b24aa669fb679e0
- Service: https://services1.arcgis.com/znO8Hz1SuVVohYhZ/arcgis/rest/services/Emergency_Response_OEM_Public/FeatureServer
- Layer: `Incident` (`esriGeometryPoint`)
- Owner: `DeschutesCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
