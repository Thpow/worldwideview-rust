# Manholes

WorldWideView Rust data-source package for `arcgis.30bda9ae9f8f.l0`.

ArcGIS FeatureServer layer 'Manholes' from 'Manholes'. This layer contains the Manholes in the City of Round Rock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30bda9ae9f8f4702bef365c314056c3c
- Service: https://services.arcgis.com/KaARkuoKF9vrGr3P/arcgis/rest/services/Manholes1/FeatureServer
- Layer: `Manholes` (`esriGeometryPoint`)
- Owner: `roundrockgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
