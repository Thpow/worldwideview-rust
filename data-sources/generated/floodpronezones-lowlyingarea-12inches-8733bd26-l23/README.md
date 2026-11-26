# Flood Prone Zones — Low Lying Area 12Inches

WorldWideView Rust data-source package for `arcgis.8733bd26b444.l23`.

ArcGIS FeatureServer layer 'LowLyingArea_12Inches' from 'FloodProneZones'. This dataset contains the following layers; - Low Lying Areas 12 inches above sea level - Low Lying Areas 24 inches above sea level - 2019 Oakland Flood Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8733bd26b44442118f744e3954c72921
- Service: https://services.arcgis.com/9tC74aDHuml0x5Yz/arcgis/rest/services/FloodProneZones/FeatureServer
- Layer: `LowLyingArea_12Inches` (`esriGeometryPolygon`)
- Owner: `jpunzalan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
