# tribal government

WorldWideView Rust data-source package for `arcgis.ee52da373094.l0`.

ArcGIS FeatureServer layer 'tribal_government' from 'tribal_government'. This layer was created to represent the general boundaries of the 12 Tribal lands in the State of Minnesota for cartographic mapping and planning-level spatial analysis. This layer is derived from legal descriptions, but should not be used for survey-grade applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee52da3730944295a0462e2862fd1f65
- Service: https://services1.arcgis.com/RQG3sksSXcoDoIfj/arcgis/rest/services/tribal_government/FeatureServer
- Layer: `tribal_government` (`esriGeometryPolygon`)
- Owner: `U_of_M_guest3_MDH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
