# External CDPW Wildlife Species Data — Bighorn Migration Patterns

WorldWideView Rust data-source package for `arcgis.488584f0c130.l8`.

ArcGIS FeatureServer layer 'Bighorn Migration Patterns' from 'EXTERNAL CDPW Wildlife Species Data'. Colorado Parks and Wildlife information on wildlife distributions provided to public and private agencies and individuals, for environmental assessment, proprietary land management resource planning and general scientific reference.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=488584f0c1304018a39294b90449bafd
- Service: https://services5.arcgis.com/ttNGmDvKQA7oeDQ3/ArcGIS/rest/services/CPWSpeciesData/FeatureServer
- Layer: `Bighorn Migration Patterns` (`esriGeometryPolyline`)
- Owner: `HeatherW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
