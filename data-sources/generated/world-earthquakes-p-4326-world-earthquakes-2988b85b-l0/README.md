# P 4326 World Earthquakes

WorldWideView Rust data-source package for `arcgis.2988b85ba139.l0`.

ArcGIS FeatureServer layer 'P__4326__World__Earthquakes' from 'World Earthquakes'. World Earthquakes 2008-2018 with magnitude higher than 2.5

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2988b85ba13942b3899c9a37305bc0ae
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Christchurch_Earthquakes/FeatureServer
- Layer: `P__4326__World__Earthquakes` (`esriGeometryPoint`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
