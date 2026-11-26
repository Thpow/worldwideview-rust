# Runways

WorldWideView Rust data-source package for `arcgis.110af7b8a942.l0`.

ArcGIS FeatureServer layer 'Runways' from 'Runways'. This data provides users with information about the runway locations and attributes for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=110af7b8a9424a59a3fb1d8fc69a2172
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/Runways_View/FeatureServer
- Layer: `Runways` (`esriGeometryPolygon`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
