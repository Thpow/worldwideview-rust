# Burn Scar Parcels

WorldWideView Rust data-source package for `arcgis.4c909e136ccc.l0`.

ArcGIS FeatureServer layer 'BurnScarParcels' from 'Burn Scar Parcels'. Parcels in the subwatersheds for the Decker, Spring Creek and Hayden Pass fires

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c909e136ccc4e55ba092dfc1e4def53
- Service: https://services9.arcgis.com/m0KJ6BUXY5Mauo2J/arcgis/rest/services/BurnScarParcels/FeatureServer
- Layer: `BurnScarParcels` (`esriGeometryPolygon`)
- Owner: `ArkCollaborative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
