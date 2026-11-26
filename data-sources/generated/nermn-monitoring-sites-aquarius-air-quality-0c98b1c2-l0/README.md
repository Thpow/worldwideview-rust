# NERMN Monitoring Sites (Aquarius) — Air Quality

WorldWideView Rust data-source package for `arcgis.0c98b1c28a5b.l0`.

ArcGIS FeatureServer layer 'Air Quality' from 'NERMN Monitoring Sites (Aquarius)'. All Natural Environment Regional Monitoring Network (NERMN) sites by type.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c98b1c28a5b4991b5e10bad84e96e7d
- Service: https://services1.arcgis.com/TWsoAGve3wb3oFHK/arcgis/rest/services/NERMN_Monitoring_Sites_Aquarius/FeatureServer
- Layer: `Air Quality` (`esriGeometryPoint`)
- Owner: `BOPRCPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
