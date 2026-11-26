# PARKS - Vegetation Surveys — VegPolys

WorldWideView Rust data-source package for `arcgis.40be556577c8.l0`.

ArcGIS FeatureServer layer 'VegPolys' from 'PARKS - Vegetation Surveys'. The WSPRC Vegetation survey database is derived from various field studies conducted from 2006 to 2022 in Washington State Parks by Pacific Biodiversity Institute (PBI) and others on behalf of Washington State Parks & Recreation Commission.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=40be556577c84f82a4d3f7322767076d
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/Vegetation_Surveys_2018/FeatureServer
- Layer: `VegPolys` (`esriGeometryPolygon`)
- Owner: `brian.hall@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
