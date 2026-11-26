# Georgia Ecoregions

WorldWideView Rust data-source package for `arcgis.e75c9b997556.l1`.

ArcGIS FeatureServer layer 'Georgia Ecoregions' from 'Georgia Ecoregions'. This layer contains the boundaries of the six Level III ecoregions of Georgia. Three of these six ecoregions overlap with the Metropolitan North Georgia Water Planning District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e75c9b9975564bddb9381df5d9d55f99
- Service: https://services1.arcgis.com/Ug5xGQbHsD8zuZzM/arcgis/rest/services/Ecoregions/FeatureServer
- Layer: `Georgia Ecoregions` (`esriGeometryPolygon`)
- Owner: `smiller_arc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
