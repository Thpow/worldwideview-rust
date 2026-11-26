# Fall 2019 Sources detected by Aviris-NG and GAO provided by NASA-JPL / U. Arizona — Sources

WorldWideView Rust data-source package for `arcgis.e647d5a50941.l0`.

ArcGIS FeatureServer layer 'Sources' from 'Fall 2019 Sources detected by AVIRIS-NG and GAO provided by NASA-JPL / U. Arizona'. This dataset includes the aggregated emission sources detected during the Fall 2019 deployment of the AVIRIS-NG and GAO aircraft in the Permian Basin. Operator attribution as well as dates of first and last detection are determined by EDF and their details are available in the project methodology here: https://www.edf.org/sites/default/files/docume

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e647d5a509414280aa7a1fa9e04d5631
- Service: https://services6.arcgis.com/HJzJQeO8rbTv2jiF/arcgis/rest/services/JPL_and_UAZ_Sources_detected_by_AVARIS_NG_and_GAO/FeatureServer
- Layer: `Sources` (`esriGeometryPoint`)
- Owner: `StoneEnvironmental_edfmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
