# Flash Flood - Stream Data — Streams

WorldWideView Rust data-source package for `arcgis.2ff34a82de78.l0`.

ArcGIS FeatureServer layer 'Streams' from 'Flash Flood - Stream Data'. This dataset contains stream flowlines for the AOI. Flowlines were originally obtained from the USGS NHDPlusHR datasets. Additional variables were added to the original dataset to quantify flash flood risk on the Colorado Plateau.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ff34a82de78451ab5e434c233fe308b
- Service: https://services1.arcgis.com/2exN3kG1f2h7coIQ/arcgis/rest/services/Flash_Flood_-_Stream_Data/FeatureServer
- Layer: `Streams` (`esriGeometryPolyline`)
- Owner: `u1427237@utah.edu_UofU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
