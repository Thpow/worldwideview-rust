# Annual DYFI Features — Cumulative DYFI

WorldWideView Rust data-source package for `arcgis.4932227ff1ab.l25`.

ArcGIS FeatureServer layer 'Cumulative DYFI' from 'Annual DYFI Features'. Intended to be used with the Annual DYFI? Web Application. For more information on DYFI data please visit: https://earthquake.usgs.gov/data/dyfi/background.php#mmi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4932227ff1ab4119b346a18e1c3c5efe
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Annual_DYFI_Features/FeatureServer
- Layer: `Cumulative DYFI` (`esriGeometryPolygon`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
