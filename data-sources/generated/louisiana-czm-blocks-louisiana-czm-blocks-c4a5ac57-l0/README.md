# Louisiana CZM Blocks

WorldWideView Rust data-source package for `arcgis.c4a5ac57e649.l0`.

ArcGIS FeatureServer layer 'LOUISIANA_CZM_BLOCKS' from 'LOUISIANA_CZM_BLOCKS'. (9,673 Blocks) This feature service contains OCS blocks that are within the Louisiana Coastal Zone Management Area. It is used to support coastal and ocean planning and other activities pursuant to the Energy Policy Act, Coastal Zone Management Act, Magnuson-Stevens Fishery Cons. These block polygons and other cadastre information the BOEM products

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4a5ac57e64948b6be57c3331cd0a6ac
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/LOUISIANA_CZM_BLOCKS/FeatureServer
- Layer: `LOUISIANA_CZM_BLOCKS` (`esriGeometryPolygon`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
