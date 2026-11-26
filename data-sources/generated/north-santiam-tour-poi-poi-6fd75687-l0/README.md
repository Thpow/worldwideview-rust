# North_Santiam_Tour_POI: POI

WorldWideView Rust data-source package for `arcgis.6fd756871a0e.l0`.

ArcGIS FeatureServer layer 'POI' from 'North_Santiam_Tour_POI'. Points of Interest within the North Santiam River Watershed. Stars indicate various historical, and present sites that pertain to the City of Salem's Public Works services, specific to drinking water and water quality.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fd756871a0e4ee3a2c5ab4fa0a7f3db
- Service: https://services.arcgis.com/kIA6yS9KDGqZL7U3/arcgis/rest/services/North_Santiam_Tour_POI/FeatureServer
- Layer: `POI` (`esriGeometryPoint`)
- Owner: `SalemGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
