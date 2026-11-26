# Public Boat Ramps — BoatRamps Public

WorldWideView Rust data-source package for `arcgis.d784c027ca19.l0`.

ArcGIS FeatureServer layer 'BoatRamps_Public' from 'Public Boat Ramps'. Location of boat ramps in Texas for freshwater and saltwater. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d784c027ca19442f906dec7ffa1000c1
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/BoatRamps_Public/FeatureServer
- Layer: `BoatRamps_Public` (`esriGeometryPoint`)
- Owner: `TPWD_InlandFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
