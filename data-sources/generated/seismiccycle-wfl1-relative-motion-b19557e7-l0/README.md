# Seismic Cycle — Relative Motion

WorldWideView Rust data-source package for `arcgis.b19557e767ed.l0`.

ArcGIS FeatureServer layer 'Relative Motion' from 'SeismicCycle_WFL1'. Study presenting the seismic geology and the subduction of Juan de Fuca tectonic plate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b19557e767ed4e07a9abf1f7fa98dbf7
- Service: https://services.arcgis.com/6DIQcwlPy8knb6sg/arcgis/rest/services/SeismicCycle_WFL1/FeatureServer
- Layer: `Relative Motion` (`esriGeometryPoint`)
- Owner: `Witek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
