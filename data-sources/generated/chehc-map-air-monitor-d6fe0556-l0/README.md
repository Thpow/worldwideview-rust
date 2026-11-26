# ChEHC Map — Air Monitor

WorldWideView Rust data-source package for `arcgis.d6fe0556b133.l0`.

ArcGIS FeatureServer layer 'Air Monitor' from 'ChEHC Map'. Air pollution and related environmental health features of the Edmonton CMA for a ChEHC reference map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6fe0556b1334f57acd6c3eb5bde264d
- Service: https://services1.arcgis.com/CQDK7abdVpczSUjn/arcgis/rest/services/ChEHC_Map/FeatureServer
- Layer: `Air Monitor` (`esriGeometryPoint`)
- Owner: `charlene.nielsen_UofA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
