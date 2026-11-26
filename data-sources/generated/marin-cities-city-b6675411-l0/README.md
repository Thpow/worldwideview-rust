# Marin Cities — city

WorldWideView Rust data-source package for `arcgis.b667541189ba.l0`.

ArcGIS FeatureServer layer 'city' from 'Marin Cities'. Data are maintained as a visual aid for determining incorporated and unincorporated areas in Marin County. Data are used for map creation and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b667541189ba45a686c998d4132e6317
- Service: https://services6.arcgis.com/T8eS7sop5hLmgRRH/arcgis/rest/services/city/FeatureServer
- Layer: `city` (`esriGeometryPolygon`)
- Owner: `michelle.jennings@marincounty.gov_MarinCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
