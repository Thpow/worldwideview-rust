# Active Volcanoes (BOPRC Publisher)

WorldWideView Rust data-source package for `arcgis.e9f981030882.l0`.

ArcGIS FeatureServer layer 'ActiveVolcanoes' from 'Active Volcanoes'. Active Volcanoes in the Bay of Plenty

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9f9810308824c95a552c9fd00051dd5
- Service: https://services1.arcgis.com/TWsoAGve3wb3oFHK/arcgis/rest/services/Active_Volcanoes/FeatureServer
- Layer: `ActiveVolcanoes` (`esriGeometryPoint`)
- Owner: `BOPRCPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
