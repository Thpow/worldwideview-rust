# High tide — 2050s

WorldWideView Rust data-source package for `arcgis.55b5f5ef3b1e.l0`.

ArcGIS FeatureServer layer '2050s' from 'High tide'. Future Mean Monthly High Water (MMHW) projections for 2100s, 2080s, 2050s released by the NPCC March 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55b5f5ef3b1e481f991745426fbf2d76
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/High_Tides_2050s_2080s_2100s/FeatureServer
- Layer: `2050s` (`esriGeometryPolygon`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
