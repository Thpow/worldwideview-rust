# Arkansas Major Land Resource Areas

WorldWideView Rust data-source package for `arcgis.c9167258dc09.l0`.

ArcGIS FeatureServer layer 'Arkansas_Major_Land_Resource_Areas' from 'Arkansas Major Land Resource Areas'. Major Land Resource Areas of Arkansas including dominant soil orders, soil temperature regimes and soil moisture regimes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9167258dc094b0f998f040e5874b937
- Service: https://services.arcgis.com/SXbDpmb7xQkk44JV/arcgis/rest/services/Arkansas_Major_Land_Resource_Areas/FeatureServer
- Layer: `Arkansas_Major_Land_Resource_Areas` (`esriGeometryPolygon`)
- Owner: `NRCS_Soils_Official`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
