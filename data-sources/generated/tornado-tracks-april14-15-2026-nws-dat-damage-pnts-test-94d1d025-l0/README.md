# nws dat damage pnts test

WorldWideView Rust data-source package for `arcgis.94d1d0254096.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts_test' from 'Tornado Tracks April14-15 2026'. Tornado track data from GRR weather office from the April 14-15, 2026 tornadoes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94d1d02540964fb590d444028c0eccad
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/Tornado_Tracks_April14-15_2026/FeatureServer
- Layer: `nws_dat_damage_pnts_test` (`esriGeometryPoint`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
