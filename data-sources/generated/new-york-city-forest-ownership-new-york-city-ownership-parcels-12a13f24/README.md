# New York City Forest Ownership — New York City Ownership Parcels

WorldWideView Rust data-source package for `arcgis.12a13f247179.l25`.

ArcGIS FeatureServer layer 'New York City Ownership Parcels' from 'New York City Forest Ownership'. This layer displays the different ownership forests that overlay with the Urban Forest Patches. The layer displays the ownership forest types for New York City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12a13f24717944febc102c64bcb64862
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/New_York_City_Ownership_Parcels/FeatureServer
- Layer: `New York City Ownership Parcels` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
