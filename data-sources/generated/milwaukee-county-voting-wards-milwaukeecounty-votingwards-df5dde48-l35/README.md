# Milwaukee County Voting Wards: MilwaukeeCounty_VotingWards

WorldWideView Rust data-source package for `arcgis.df5dde48adea.l35`.

ArcGIS FeatureServer layer 'MilwaukeeCounty_VotingWards' from 'Milwaukee County Voting Wards'. Polygons representing municipal voting wards in Milwaukee County, based on Census 2020 boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df5dde48adea4f0aac3729e04d24c6dc
- Service: https://services2.arcgis.com/s1wgJQKbKJihhhaT/arcgis/rest/services/Milwaukee_County_Voting_Wards/FeatureServer
- Layer: `MilwaukeeCounty_VotingWards` (`esriGeometryPolygon`)
- Owner: `DataCurator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
