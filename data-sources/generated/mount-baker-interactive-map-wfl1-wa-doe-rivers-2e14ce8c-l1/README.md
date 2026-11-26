# Mount Baker Interactive Map — WA DOE Rivers

WorldWideView Rust data-source package for `arcgis.2e14ce8cd47b.l1`.

ArcGIS FeatureServer layer 'WA_DOE_Rivers' from 'Mount Baker Interactive Map_WFL1'. Mount Baker (elev. 10,786 ft) is home to multiple glaciers from which approximately 30 tributaries drain into the Nooksack and Baker Rivers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e14ce8cd47b4279b8272763ab09054a
- Service: https://services.arcgis.com/qboYD3ru0louQq4F/arcgis/rest/services/Mount_Baker_Interactive_Map_WFL1/FeatureServer
- Layer: `WA_DOE_Rivers` (`esriGeometryPolyline`)
- Owner: `vauxs_wwu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
