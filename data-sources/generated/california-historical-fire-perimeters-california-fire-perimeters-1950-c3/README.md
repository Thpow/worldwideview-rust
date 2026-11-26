# California Historical Fire Perimeters — California Fire Perimeters (1950+)

WorldWideView Rust data-source package for `arcgis.c3c10388e3b2.l2`.

ArcGIS FeatureServer layer 'California Fire Perimeters (1950+)' from 'California Historical Fire Perimeters'. CAL FIRE Historical Wildland Fire Perimeters nominated to Living Atlas. The service includes layers that are data subsets symbolized by size and year. Hosted on CAL FIRE AGOL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3c10388e3b24cec8a954ba10458039d
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/California_Historic_Fire_Perimeters/FeatureServer
- Layer: `California Fire Perimeters (1950+)` (`esriGeometryPolygon`)
- Owner: `kwallin.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
