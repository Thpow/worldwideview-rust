# NW Kansas Housing Data

WorldWideView Rust data-source package for `arcgis.fbbfc2d4de98.l305`.

ArcGIS FeatureServer layer 'Population Percent Change 2010-2020' from 'NW_Kansas_Housing_Data'. NW_Kansas_Housing_Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fbbfc2d4de9849da932131579d905d2c
- Service: https://services1.arcgis.com/Cb0IBWD8pc1U8LHX/arcgis/rest/services/NW_Kansas_Housing_Data/FeatureServer
- Layer: `Population Percent Change 2010-2020` (`esriGeometryPolygon`)
- Owner: `fhauss_RDG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
