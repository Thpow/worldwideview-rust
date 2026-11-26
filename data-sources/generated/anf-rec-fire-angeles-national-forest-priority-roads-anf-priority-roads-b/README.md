# ANF Rec & Fire — ANF Priority roads (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.bf36e51b1eaa.l0`.

ArcGIS FeatureServer layer 'ANF_Priority_roads' from 'ANF Rec & Fire: Angeles National Forest Priority Roads'. This is polyline layer that contains Angeles National Forest select priority roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf36e51b1eaa48b4b6c91e1e27518205
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/ANF_Priority_roads/FeatureServer
- Layer: `ANF_Priority_roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
