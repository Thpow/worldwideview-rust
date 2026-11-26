# TetraTech Avalanche

WorldWideView Rust data-source package for `arcgis.9cf561fc4988.l0`.

ArcGIS FeatureServer layer 'av_haz_designation_20220420_clip' from 'TetraTech_Avalanche'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9cf561fc49884920994b4eda5b3487ae
- Service: https://services7.arcgis.com/4r7X428DCgHGzmxO/arcgis/rest/services/TetraTech_Avalanche/FeatureServer
- Layer: `av_haz_designation_20220420_clip` (`esriGeometryPolygon`)
- Owner: `kavanaugh_olivia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
