# Fall 2019 Plumes detected by Aviris-NG and GAO provided by NASA-JPL / U. Arizona — Plumes

WorldWideView Rust data-source package for `arcgis.91f40a66f75c.l0`.

ArcGIS FeatureServer layer 'Plumes' from 'Fall 2019 Plumes detected by AVIRIS-NG and GAO provided by NASA-JPL / U. Arizona'. This dataset includes the detections of individual CH4 plumes during the Fall 2019 deployment of the AVIRIS-NG and GAO aircraft in the Permian Basin. Operator attribution for each plume is determined by EDF and details are available in the project methodology here: https://www.edf.org/sites/default/files/documents/PermianMapMethodology_1.pdf. Remai

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91f40a66f75c417fb13f57a4231ade7e
- Service: https://services6.arcgis.com/HJzJQeO8rbTv2jiF/arcgis/rest/services/JPL_and_UAZ_Plumes_detected_by_AVARIS_NG_and_GAO/FeatureServer
- Layer: `Plumes` (`esriGeometryPoint`)
- Owner: `StoneEnvironmental_edfmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
