# Storm Tide Pathway Martha's Vineyard - Inundation Extent Planes — 4.5ft MLLW Total Water Level

WorldWideView Rust data-source package for `arcgis.b75be122198f.l4`.

ArcGIS FeatureServer layer '4.5ft MLLW Total Water Level' from 'Storm Tide Pathway Martha's Vineyard - Inundation Extent Planes'. Based on the Storm Tide Pathways (STP) project of 2022 for Martha's Vineyard, these are the inundation planes that correspond to the respective Total Water Levels relative to vertical datum MLLW (Mean Lowwer Low Water). Each 'plane' covers the full spatial extent of flooding given a Total Water Level of X feet MLLW. Per the stormtides.org website: 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b75be122198f4b509bb0fae4e892fdba
- Service: https://services1.arcgis.com/FNsEJ848HT5uDOHD/arcgis/rest/services/Storm_Tide_Pathway_Marthas_Vineyard___Inundation_Extent_Planes/FeatureServer
- Layer: `4.5ft MLLW Total Water Level` (`esriGeometryPolygon`)
- Owner: `mvdukes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
