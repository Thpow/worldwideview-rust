# Volcanoes WM — Volcanoes

WorldWideView Rust data-source package for `arcgis.3a333581c38e.l1`.

ArcGIS FeatureServer layer 'Volcanoes' from 'Volcanoes WM_WFL1'. Worlds largest volcanoes by their type and altitude

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a333581c38e4dc1acaca448230f7f9d
- Service: https://services.arcgis.com/6DIQcwlPy8knb6sg/arcgis/rest/services/Volcanoes_WM_WFL1/FeatureServer
- Layer: `Volcanoes` (`esriGeometryPoint`)
- Owner: `Witek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
