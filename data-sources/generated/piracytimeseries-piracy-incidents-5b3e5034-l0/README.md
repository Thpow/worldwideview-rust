# Piracy Time Series — Piracy Incidents

WorldWideView Rust data-source package for `arcgis.5b3e5034dfc3.l0`.

ArcGIS FeatureServer layer 'Piracy Incidents' from 'PiracyTimeSeries'. Time-enabled Modern Piracy layers broken down by type of attack

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b3e5034dfc340e1b0608c48ca40edab
- Service: https://services.arcgis.com/SgB3dZDkkUxpEHxu/arcgis/rest/services/PiracyTimeSeries/FeatureServer
- Layer: `Piracy Incidents` (`esriGeometryPoint`)
- Owner: `JackHorton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
