# MidAtlantic Resiliency Link Type

WorldWideView Rust data-source package for `arcgis.49efd87efac1.l0`.

ArcGIS FeatureServer layer 'MidAtlantic_Resiliency_Link_Type' from 'MidAtlantic Resiliency Link Type'. This shapefile represents a visual GIS analysis of the proposed transmission line path for the MidAtlantic Resiliency Link. It was created independently and is not an official dataset from the company. Each segment is categorized based on corridor type: 1 = New transmission path – segments proposed along entirely new corridors, representing the hig

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49efd87efac14cd68e459b571a0a083a
- Service: https://services3.arcgis.com/yBpcgwrSzC8e9mEj/arcgis/rest/services/MidAtlantic_Resiliency_Link_Type/FeatureServer
- Layer: `MidAtlantic_Resiliency_Link_Type` (`esriGeometryPolyline`)
- Owner: `JLitten@frostburg.edu_FrostburgMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
