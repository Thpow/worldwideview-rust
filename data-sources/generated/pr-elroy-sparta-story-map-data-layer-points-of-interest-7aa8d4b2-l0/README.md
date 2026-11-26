# Points of Interest (Wi DNR)

WorldWideView Rust data-source package for `arcgis.7aa8d4b2575a.l0`.

ArcGIS FeatureServer layer 'Points_of_Interest' from 'PR: Elroy-Sparta Story Map Data layer'. Points of interest, municipalities and trails along the Elroy-Sparta State Trail.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7aa8d4b2575a4af3bd258f4e50efef2b
- Service: https://services5.arcgis.com/Ul9AyFFeFTjf08DW/arcgis/rest/services/ESST_Story_Map_Data/FeatureServer
- Layer: `Points_of_Interest` (`esriGeometryPoint`)
- Owner: `Wi_DNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
