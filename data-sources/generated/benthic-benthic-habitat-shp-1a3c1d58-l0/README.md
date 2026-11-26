# benthic — benthic habitat shp

WorldWideView Rust data-source package for `arcgis.1a3c1d58c422.l0`.

ArcGIS FeatureServer layer 'benthic_habitat_shp' from 'benthic'. The National Ocean Service is conducting a map production effort to digitally map biotic resources and coordinate a long-term monitoring program that can detect and predict change in U.S. coral reefs, and their associated habitats and biological communities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a3c1d58c422449fbb2393d65730a1ba
- Service: https://services1.arcgis.com/CD5mKowwN6nIaqd8/arcgis/rest/services/benthic_habitat_shp/FeatureServer
- Layer: `benthic_habitat_shp` (`esriGeometryPolygon`)
- Owner: `curriel@oregonstate.edu_OSUGISci`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
