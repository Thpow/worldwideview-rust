# DNREC Monitoring Network — Non-Public Wells

WorldWideView Rust data-source package for `arcgis.33c167ac660e.l0`.

ArcGIS FeatureServer layer 'Non-Public Wells' from 'DNREC Monitoring Network'. DNREC air monitoring stations and wells that are not part of Public Drinking Water Systems.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33c167ac660e4eb48279a0681e3f65b5
- Service: https://enterprise.firstmap.delaware.gov/arcgis/rest/services/Environmental/DE_DNREC_Monitoring_Network/FeatureServer
- Layer: `Non-Public Wells` (`esriGeometryPoint`)
- Owner: `FirstMap@De`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
