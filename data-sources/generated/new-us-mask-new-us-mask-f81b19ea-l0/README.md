# New_US_Mask: New US Mask

WorldWideView Rust data-source package for `arcgis.f81b19ea188f.l0`.

ArcGIS FeatureServer layer 'New US Mask' from 'New_US_Mask'. US State boundaries from ESRI from 2017 based off of US Census data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f81b19ea188f4593a829d3022f1c0ae4
- Service: https://services2.arcgis.com/qXZbWTdPDbTjl7Dy/arcgis/rest/services/New_US_Mask/FeatureServer
- Layer: `New US Mask` (`esriGeometryPolygon`)
- Owner: `osegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
