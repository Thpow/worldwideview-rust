# BLM AZ Grazing Allotments and Pastures — BLM AZ Grazing Allotment (Polygon)

WorldWideView Rust data-source package for `arcgis.b81b0e490993.l0`.

ArcGIS FeatureServer layer 'BLM AZ Grazing Allotment (Polygon)' from 'BLM AZ Grazing Allotments and Pastures'. This dataset depicts the boundaries of livestock grazing allotments and pastures in Arizona as part of the AZ Bureau of Land Management (BLM) grazing program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b81b0e4909934f2da26a1ee452d5c64a
- Service: https://gis.blm.gov/azarcgis/rest/services/range/BLM_AZ_GRA/FeatureServer
- Layer: `BLM AZ Grazing Allotment (Polygon)` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_az`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
