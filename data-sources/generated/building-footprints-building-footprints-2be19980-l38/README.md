# Building Footprints

WorldWideView Rust data-source package for `arcgis.2be19980f244.l38`.

ArcGIS FeatureServer layer 'Building Footprints' from 'Building Footprints'. This dataset contains building footprints that were generated/updated as part of the 2023 Orthophoto flight.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2be19980f2444b08832e4f3bf6c46ad8
- Service: https://services1.arcgis.com/WxiLK82TWf8W3O3f/arcgis/rest/services/OpenData_Building_Footprints/FeatureServer
- Layer: `Building Footprints` (`esriGeometryPolygon`)
- Owner: `niagararegion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
