# Equity Index2020

WorldWideView Rust data-source package for `arcgis.8a2ceefaad8a.l0`.

ArcGIS FeatureServer layer 'EquityIndex2020' from 'Equity Index 2020 Census revision Aug 2023'. Hosted Layer representing the analysis done by Kobel Solutions to analyze several census demographic markers to create a composite weighted index score on a scale from 0-100. We have simplified the index score into 5 equal classifications (lowest, low, average, high, highest). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a2ceefaad8a4c56bf7c9286b4b081c7
- Service: https://services.arcgis.com/oNvpY90qsPDizwkN/arcgis/rest/services/Equity_Index_2020_Census_revision_Aug_2023/FeatureServer
- Layer: `EquityIndex2020` (`esriGeometryPolygon`)
- Owner: `CityOfVancouverGISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
