# Incident Template — Incident Resources

WorldWideView Rust data-source package for `arcgis.6e5c38441c1b.l0`.

ArcGIS FeatureServer layer 'Incident Resources' from 'Incident Template'. A feature service that show natural and man related hazards. Also includes public alert warning with incident zone such as hot, warm, and cold zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e5c38441c1b42a0902e485d1edf0ec6
- Service: https://services6.arcgis.com/XpyWTDYqLlWnNWDq/arcgis/rest/services/Incident_Template/FeatureServer
- Layer: `Incident Resources` (`esriGeometryPoint`)
- Owner: `mdgeoshareAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
