# Common Layers — Potentially Contaminated Site Locations

WorldWideView Rust data-source package for `arcgis.bae0fc7bf941.l0`.

ArcGIS FeatureServer layer 'Potentially Contaminated Site Locations' from 'Common Layers'. Low Impact Development (LID) Infeasibility common layers consist of a number of products used in the creation of LID Best Management Practice (BMP) datasets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bae0fc7bf9414c1bb5d94b6c675fe3a5
- Service: https://services3.arcgis.com/DLryYCwhA8W7Jq7Q/arcgis/rest/services/Common_Layers_Final/FeatureServer
- Layer: `Potentially Contaminated Site Locations` (`esriGeometryPoint`)
- Owner: `gissupport_seatac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
