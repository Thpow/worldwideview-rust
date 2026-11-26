# NC Broadband Block Summary — NC Fixed Dec2020 Block Summary

WorldWideView Rust data-source package for `arcgis.de314a6feda2.l0`.

ArcGIS FeatureServer layer 'NC_Fixed_Dec2020_v1_BlockSummary' from 'NC_Broadband_BlockSummary'. This data summarizes FCC reported Broadband Service per census block using the available technologies deployed in each block to determine speeds and a count of the number of providers in each block. Blocks are then categorized into speed tiers based on the technical capabilities of each technology. In blocks that have multiple technologies availabl

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de314a6feda24c1b9745ddb27bf54fa3
- Service: https://services5.arcgis.com/mSDBiLWaIfH92NqI/arcgis/rest/services/NC_Broadband_BlockSummary/FeatureServer
- Layer: `NC_Fixed_Dec2020_v1_BlockSummary` (`esriGeometryPolygon`)
- Owner: `bdshelton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
