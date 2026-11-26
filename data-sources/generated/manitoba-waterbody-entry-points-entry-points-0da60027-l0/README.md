# Manitoba Waterbody Entry Points

WorldWideView Rust data-source package for `arcgis.0da6002741a6.l0`.

ArcGIS FeatureServer layer 'Entry_Points' from 'Manitoba_Waterbody_Entry_Points'. This point layer dataset contains information on Manitoba waterbody access points including boat launches, overland routes and tunnels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0da6002741a64f21a6466a7c4e1df276
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Waterbody_Entry_Points/FeatureServer
- Layer: `Entry_Points` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
