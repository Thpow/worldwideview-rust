# Park Sites

WorldWideView Rust data-source package for `arcgis.a1ab19af97e4.l0`.

ArcGIS FeatureServer layer 'ParkSites_' from 'Park Sites'. Town of Summerville parks and recreation sites with hours, contacts, acreage, and amenities such as playgrounds, ball fields, trails, restrooms, dog parks, boat and kayak launches.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1ab19af97e4437abbbac127b764d46c
- Service: https://services8.arcgis.com/0zSnoqwLCR3i1Yfw/arcgis/rest/services/Park_Sites/FeatureServer
- Layer: `ParkSites_` (`esriGeometryPolygon`)
- Owner: `croberts226`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
